use bevy::{
    camera::RenderTarget,
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    window::{
        CursorOptions, Monitor, MonitorSelection, PrimaryMonitor, WindowLevel, WindowMode,
        WindowRef,
    },
};

use crate::camera::SceneCamera;
use crate::config::AppConfig;
use crate::effects::CameraEffectsSettings;
use crate::recent_changes::RecentChangesState;

pub(crate) struct ExternalOutput {
    monitor: Entity,
    window: Entity,
    camera: Entity,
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
    scene_camera: Single<
        (
            &Transform,
            &Projection,
            &Tonemapping,
            &CameraEffectsSettings,
        ),
        With<SceneCamera>,
    >,
    mut output_cameras: Query<(&mut Transform, &mut CameraEffectsSettings), Without<SceneCamera>>,
) {
    let toggle = keys.just_pressed(KeyCode::F6);
    let (transform, projection, tonemapping, effects) = *scene_camera;

    let status = if let Some(output) = active_output.as_ref() {
        let monitor_connected = monitors.contains(output.monitor);
        let window_open = windows.contains(output.window);
        if !toggle && monitor_connected && window_open {
            if let Ok((mut output_transform, mut output_effects)) =
                output_cameras.get_mut(output.camera)
            {
                output_transform.set_if_neq(*transform);
                *output_effects = *effects;
            }
            return;
        }

        commands.entity(output.window).try_despawn();
        commands.entity(output.camera).try_despawn();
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
            // UI is routed to the main window's cameras. The default render layer
            // here also keeps the operator's spawn-debug wireframe off the output.
            let camera = commands
                .spawn((
                    Camera3d::default(),
                    RenderTarget::Window(WindowRef::Entity(window)),
                    *transform,
                    projection.clone(),
                    *tonemapping,
                    *effects,
                ))
                .id();
            *active_output = Some(ExternalOutput {
                monitor,
                window,
                camera,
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::window::PrimaryWindow;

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

        world.despawn(secondary);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        let world = app.world_mut();
        assert_eq!(windows.iter(world).count(), 1);
        assert!(world.get::<Window>(main_window).is_some());
        assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);
    }

    fn press_toggle(app: &mut App) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset(KeyCode::F6);
        keys.press(KeyCode::F6);
        app.update();
    }
}
