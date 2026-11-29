use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::camera::CameraRenderGraph,
    window::{
        CursorOptions, Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, WindowLevel,
        WindowMode, WindowRef,
    },
};

use crate::camera::SceneCamera;
use crate::config::AppConfig;
use crate::effects::CameraEffectsSettings;
use crate::recent_changes::RecentChangesState;

mod render;

pub(crate) use render::ExternalOutputPlugin;

use self::render::{ExternalOutputCamera, ExternalOutputGraph};

pub(crate) struct ExternalOutput {
    monitor: Entity,
    window: Entity,
    presentation_camera: Entity,
    fallback_camera: Option<Entity>,
}

pub(crate) fn external_output_system(
    mut commands: Commands,
    mut active_output: Local<Option<ExternalOutput>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    app_config: Res<AppConfig>,
    mut recent_changes: ResMut<RecentChangesState>,
    monitors: Query<(Entity, &Monitor), Without<PrimaryMonitor>>,
    windows: Query<(), With<Window>>,
    controller: Single<&Window, With<PrimaryWindow>>,
    scene_camera: Single<
        (
            &Transform,
            &Projection,
            &Tonemapping,
            &CameraEffectsSettings,
        ),
        With<SceneCamera>,
    >,
) {
    let toggle = keys.just_pressed(KeyCode::F6);

    let status = if let Some(output) = active_output.as_mut() {
        let monitor_connected = monitors.contains(output.monitor);
        let window_open = windows.contains(output.window);
        if !toggle && monitor_connected && window_open {
            sync_fallback_camera(&mut commands, output, &controller, *scene_camera);
            return;
        }

        commands.entity(output.window).try_despawn();
        commands.entity(output.presentation_camera).try_despawn();
        if let Some(camera) = output.fallback_camera {
            commands.entity(camera).try_despawn();
        }
        *active_output = None;
        if monitor_connected {
            "Off"
        } else {
            "Display disconnected"
        }
    } else if toggle {
        if let Some((monitor, _)) = monitors.iter().min_by_key(|(_, monitor)| {
            let position = monitor.physical_position;
            (position.x, position.y)
        }) {
            let window = commands
                .spawn((
                    Window {
                        title: format!("{} - External Output", app_config.window.title),
                        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Entity(monitor)),
                        present_mode: app_config.window.present_mode.into(),
                        focused: false,
                        skip_taskbar: true,
                        window_level: WindowLevel::AlwaysOnTop,
                        ..default()
                    },
                    CursorOptions {
                        visible: false,
                        ..default()
                    },
                ))
                .id();
            // This view owns the output surface. The main scene's render graph
            // writes it before the controller overlays are drawn.
            let presentation_camera = commands
                .spawn((
                    Camera::default(),
                    CameraRenderGraph::new(ExternalOutputGraph),
                    RenderTarget::Window(WindowRef::Entity(window)),
                    Projection::default(),
                    Msaa::Off,
                    RenderLayers::none(),
                    ExternalOutputCamera,
                ))
                .id();
            *active_output = Some(ExternalOutput {
                monitor,
                window,
                presentation_camera,
                fallback_camera: None,
            });
            "On"
        } else {
            "No secondary display. Use Windows Extend mode."
        }
    } else {
        return;
    };

    println!("External output: {status}");
    recent_changes.record("External output", status, time.elapsed_secs());
}

fn sync_fallback_camera(
    commands: &mut Commands,
    output: &mut ExternalOutput,
    controller: &Window,
    (transform, projection, tonemapping, effects): (
        &Transform,
        &Projection,
        &Tonemapping,
        &CameraEffectsSettings,
    ),
) {
    if controller.physical_width() > 0 && controller.physical_height() > 0 {
        if let Some(camera) = output.fallback_camera.take() {
            commands.entity(camera).try_despawn();
        }
        return;
    }

    // Bevy skips the scene camera while the minimized controller has a zero-sized
    // target. Render the scene directly to the external window during that time.
    let fallback_camera = output.fallback_camera.get_or_insert_with(|| {
        commands
            .spawn((
                Camera3d::default(),
                Camera {
                    order: 1,
                    ..default()
                },
                RenderTarget::Window(WindowRef::Entity(output.window)),
                projection.clone(),
                *tonemapping,
            ))
            .id()
    });
    commands
        .entity(*fallback_camera)
        .insert((*transform, *effects));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_output_requires_a_secondary_monitor_and_closes_on_disconnect() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time>()
            .init_resource::<AppConfig>()
            .init_resource::<RecentChangesState>()
            .add_systems(Update, external_output_system);

        let world = app.world_mut();
        let main_window = world.spawn((Window::default(), PrimaryWindow)).id();
        world.spawn((
            Camera3d::default(),
            SceneCamera,
            Tonemapping::AcesFitted,
            CameraEffectsSettings::default(),
        ));
        let monitor = Monitor {
            name: None,
            physical_height: 1080,
            physical_width: 1920,
            physical_position: IVec2::ZERO,
            refresh_rate_millihertz: None,
            scale_factor: 1.0,
            video_modes: vec![],
        };
        world.spawn((monitor.clone(), PrimaryMonitor));

        press_toggle(&mut app);
        let world = app.world_mut();
        let mut windows = world.query::<&Window>();
        assert_eq!(windows.iter(world).count(), 1);

        let secondary = world.spawn(monitor).id();
        press_toggle(&mut app);
        let world = app.world_mut();
        assert!(windows.iter(world).any(|window| {
            window.mode == WindowMode::BorderlessFullscreen(MonitorSelection::Entity(secondary))
        }));
        assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);
        assert_eq!(
            world.query::<&ExternalOutputCamera>().iter(world).count(),
            1
        );

        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        resize_controller(&mut app, main_window, 0, 0);
        let world = app.world_mut();
        assert_eq!(world.query::<&Camera3d>().iter(world).count(), 2);

        resize_controller(&mut app, main_window, 1280, 720);
        let world = app.world_mut();
        assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);

        world.despawn(secondary);
        app.update();
        let world = app.world_mut();
        assert_eq!(windows.iter(world).count(), 1);
        assert!(world.get::<Window>(main_window).is_some());
        assert_eq!(
            world.query::<&ExternalOutputCamera>().iter(world).count(),
            0
        );
        assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);
    }

    fn press_toggle(app: &mut App) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset(KeyCode::F6);
        keys.press(KeyCode::F6);
        app.update();
    }

    fn resize_controller(app: &mut App, controller: Entity, width: u32, height: u32) {
        app.world_mut()
            .get_mut::<Window>(controller)
            .unwrap()
            .resolution
            .set_physical_resolution(width, height);
        app.update();
    }
}
