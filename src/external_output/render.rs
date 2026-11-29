use bevy::{
    core_pipeline::{
        blit::{BlitPipeline, BlitPipelineKey},
        core_3d::graph::{Core3d, Node3d},
    },
    ecs::query::QueryItem,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_graph::{
            NodeRunError, RenderGraphContext, RenderGraphExt, RenderLabel, RenderSubGraph,
            ViewNode, ViewNodeRunner,
        },
        render_resource::{
            CachedRenderPipelineId, PipelineCache, RenderPassDescriptor, SpecializedRenderPipelines,
        },
        renderer::RenderContext,
        view::ViewTarget,
    },
    ui_render::graph::NodeUi,
};

use crate::camera::SceneCamera;

pub(crate) struct ExternalOutputPlugin;

impl Plugin for ExternalOutputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<ExternalOutputCamera>::default(),
            ExtractComponentPlugin::<SceneCamera>::default(),
        ));
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            .init_resource::<ExternalOutputTarget>()
            .add_systems(
                Render,
                prepare_output_target.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_render_sub_graph(ExternalOutputGraph)
            .add_render_graph_node::<ViewNodeRunner<ExternalOutputBlit>>(
                Core3d,
                BlitToExternalOutput,
            )
            .add_render_graph_edges(
                Core3d,
                (
                    Node3d::EndMainPassPostProcessing,
                    BlitToExternalOutput,
                    NodeUi::UiPass,
                ),
            );
    }
}

#[derive(Clone, Component, ExtractComponent)]
pub(super) struct ExternalOutputCamera;

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderSubGraph)]
pub(super) struct ExternalOutputGraph;

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct BlitToExternalOutput;

struct OutputTarget {
    entity: Entity,
    size: UVec2,
    pipeline: CachedRenderPipelineId,
}

#[derive(Resource, Default)]
struct ExternalOutputTarget(Option<OutputTarget>);

fn prepare_output_target(
    output: Option<Single<(Entity, &ExtractedCamera, &ViewTarget), With<ExternalOutputCamera>>>,
    mut target: ResMut<ExternalOutputTarget>,
    mut pipelines: ResMut<SpecializedRenderPipelines<BlitPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    blit_pipeline: Res<BlitPipeline>,
) {
    target.0 = output.and_then(|output| {
        let (entity, camera, view) = *output;
        let size = camera.physical_target_size?;
        let pipeline = pipelines.specialize(
            &pipeline_cache,
            &blit_pipeline,
            BlitPipelineKey {
                texture_format: view.out_texture_view_format(),
                blend_state: None,
                samples: 1,
            },
        );
        Some(OutputTarget {
            entity,
            size,
            pipeline,
        })
    });
}

#[derive(Default)]
struct ExternalOutputBlit;

impl ViewNode for ExternalOutputBlit {
    type ViewQuery = (
        &'static ViewTarget,
        &'static ExtractedCamera,
        &'static SceneCamera,
    );

    fn run(
        &self,
        _graph: &mut RenderGraphContext,
        render_context: &mut RenderContext,
        (scene, camera, _): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        let Some(destination) = &world.resource::<ExternalOutputTarget>().0 else {
            return Ok(());
        };
        let pipeline_cache = world.resource::<PipelineCache>();
        let (Some(output), Some(pipeline), Some(scene_size)) = (
            world.get::<ViewTarget>(destination.entity),
            pipeline_cache.get_render_pipeline(destination.pipeline),
            camera.physical_target_size,
        ) else {
            return Ok(());
        };

        let bind_group = world.resource::<BlitPipeline>().create_bind_group(
            render_context.render_device(),
            scene.main_texture_view(),
            pipeline_cache,
        );
        let (origin, size) = fit_scene_to_display(scene_size, destination.size);
        // Using the view's output attachment also tells Bevy to present this window.
        let mut pass = render_context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("external_output_blit"),
            color_attachments: &[Some(
                output.out_texture_color_attachment(Some(LinearRgba::BLACK)),
            )],
            ..default()
        });
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.set_viewport(origin.x, origin.y, size.x, size.y, 0.0, 1.0);
        pass.draw(0..3, 0..1);
        Ok(())
    }
}

fn fit_scene_to_display(scene_size: UVec2, display_size: UVec2) -> (Vec2, Vec2) {
    let scene_size = scene_size.as_vec2();
    let display_size = display_size.as_vec2();
    let size = (scene_size * (display_size / scene_size).min_element())
        .round()
        .clamp(Vec2::ONE, display_size);
    ((display_size - size) * 0.5, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_output_preserves_aspect_ratio_across_display_sizes() {
        let scene = UVec2::new(1440, 960);
        assert_eq!(
            fit_scene_to_display(scene, UVec2::new(1280, 800)),
            (Vec2::new(40.0, 0.0), Vec2::new(1200.0, 800.0)),
        );
        assert_eq!(
            fit_scene_to_display(scene, UVec2::new(600, 800)),
            (Vec2::new(0.0, 200.0), Vec2::new(600.0, 400.0)),
        );
    }
}
