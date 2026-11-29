use bevy::prelude::*;
use bevy::window::{ExitCondition, PresentMode};

use crate::blender_export::{
    AutomatedBlendExport, automated_blend_export_system, blender_export_input_system,
};
use crate::camera::{CameraRig, camera_input_system, camera_motion_system};
use crate::capture::{
    AutomatedCapture, LaunchConfig, ScreenshotCounter, automated_capture_system,
    manual_screenshot_input_system,
};
use crate::config::AppConfig;
use crate::control_page::{
    ControlPageInputMask, ControlPageState, control_page_input_system,
    sync_control_page_input_mask_system,
};
use crate::effect_tuner::{
    EffectTunerResetBaselines, EffectTunerState, apply_effect_tuner_system,
    capture_config_toml_reset_baseline_system, effect_tuner_input_system,
};
use crate::effects::EffectsPlugin;
use crate::external_output::{ExternalOutputPlugin, external_output_system};
use crate::generation::{NeutralParameterInputState, generation_input_system};
use crate::presets::{
    AutomatedScenePresetLoad, PresetBrowserState, automated_scene_preset_load_system,
    preset_input_system,
};
use crate::recent_changes::RecentChangesState;
use crate::scene::setup_scene;
use crate::spawn_debug::{SpawnDebugOverlayPlugin, sync_spawn_debug_overlay_system};
use crate::ui::{
    HelpOverlayState, toggle_help_overlay_system, update_effect_tuner_group_overlay_system,
    update_effect_tuner_list_overlay_system, update_effect_tuner_overlay_system,
    update_effect_tuner_reset_overlay_system, update_keyboard_help_overlay_system,
    update_parameter_change_notification_system, update_preset_overlay_system,
    update_recent_changes_overlay_system,
};

pub fn run() {
    let app_config = match AppConfig::load_from_default_path() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };

    let launch_config =
        match LaunchConfig::from_env(app_config.capture.default_capture_delay_frames) {
            Ok(config) => config,
            Err(error) => {
                eprintln!("{error}");
                return;
            }
        };

    let mut app = App::new();
    app.insert_resource(ClearColor(app_config.rendering.clear_color()))
        .insert_resource(GlobalAmbientLight {
            color: app_config.rendering.ambient_light_color(),
            brightness: app_config.rendering.ambient_light_brightness,
            ..default()
        })
        .insert_resource(app_config.clone())
        .insert_resource(CameraRig::from_config(&app_config.camera))
        .insert_resource(HelpOverlayState::default())
        .insert_resource(ControlPageState::default())
        .insert_resource(ControlPageInputMask::default())
        .insert_resource(EffectTunerState::from_config(&app_config.effects))
        .insert_resource(EffectTunerResetBaselines::default())
        .insert_resource(RecentChangesState::default())
        .insert_resource(NeutralParameterInputState::default())
        .insert_resource(PresetBrowserState::load_from_disk())
        .insert_resource(ScreenshotCounter::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: app_config.window.title.clone(),
                resolution: (app_config.window.width, app_config.window.height).into(),
                present_mode: PresentMode::from(app_config.window.present_mode),
                ..default()
            }),
            exit_condition: ExitCondition::OnPrimaryClosed,
            ..default()
        }))
        .add_plugins(EffectsPlugin)
        .add_plugins(ExternalOutputPlugin)
        .add_plugins(SpawnDebugOverlayPlugin)
        .add_systems(
            Startup,
            (
                setup_scene,
                capture_config_toml_reset_baseline_system,
                automated_scene_preset_load_system,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                control_page_input_system,
                toggle_help_overlay_system,
                preset_input_system,
                sync_control_page_input_mask_system,
                blender_export_input_system,
                effect_tuner_input_system,
                camera_input_system,
                camera_motion_system,
                generation_input_system,
                sync_spawn_debug_overlay_system,
                apply_effect_tuner_system,
                external_output_system,
                update_effect_tuner_overlay_system,
                update_effect_tuner_group_overlay_system,
                update_effect_tuner_list_overlay_system,
                update_effect_tuner_reset_overlay_system,
                update_keyboard_help_overlay_system,
                update_preset_overlay_system,
                update_recent_changes_overlay_system,
                update_parameter_change_notification_system,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                manual_screenshot_input_system,
                automated_capture_system,
                automated_blend_export_system,
            ),
        );

    if let Some(path) = launch_config.capture_path {
        app.insert_resource(AutomatedCapture::new(
            path,
            launch_config.capture_delay_frames,
        ));
    }

    if let Some(path) = launch_config.blend_export_path {
        app.insert_resource(AutomatedBlendExport::new(
            path,
            launch_config.blend_export_delay_frames,
        ));
    }

    if let Some(path) = launch_config.scene_preset_path {
        app.insert_resource(AutomatedScenePresetLoad::new(path));
    }

    app.run();
}
