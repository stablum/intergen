#[derive(Clone, Copy)]
pub(crate) struct HelpEntry {
    pub(crate) startup: &'static str,
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) overlay: &'static str,
    pub(crate) binding: &'static str,
    pub(crate) explanation: &'static str,
}

const TOP_LEVEL_HELP: [HelpEntry; 7] = [
    HelpEntry {
        startup: "F1 cycles help views",
        overlay: "F1: Cycle help views",
        binding: "F1",
        explanation: "Cycle help views.",
    },
    HelpEntry {
        startup: "F2 cycles groups/compact/list/close for the live control page",
        overlay: "F2: Open parameter groups, second press opens compact controls, third press opens the full list, fourth press closes",
        binding: "F2",
        explanation: "Open parameter groups, second press opens compact controls, third press opens the full list, fourth press closes.",
    },
    HelpEntry {
        startup: "F3 scene preset page",
        overlay: "F3: Toggle the scene preset page",
        binding: "F3",
        explanation: "Toggle the scene preset page.",
    },
    HelpEntry {
        startup: "Esc closes the current F-page",
        overlay: "Esc: Close the current F-page",
        binding: "Esc",
        explanation: "Close the current F-page.",
    },
    HelpEntry {
        startup: "F4 export Blender .blend",
        overlay: "F4: Export the current scene as a Blender .blend",
        binding: "F4",
        explanation: "Export the current scene as a Blender .blend.",
    },
    HelpEntry {
        startup: "F5 recent interactive changes page",
        overlay: "F5: Toggle the recent interactive changes page",
        binding: "F5",
        explanation: "Toggle the recent interactive changes page.",
    },
    HelpEntry {
        startup: "F6 toggles clean fullscreen output on a secondary display",
        overlay: "F6: Toggle external display output",
        binding: "F6",
        explanation: "Toggle the fullscreen scene on a secondary display with all overlays hidden.",
    },
];

const FX_HELP: [HelpEntry; 13] = [
    HelpEntry {
        startup: "Up/Down selects a parameter group on the first F2 page",
        overlay: "In first F2 page: Up / Down select parameter group",
        binding: "Up / Down",
        explanation: "In the first F2 page, select a parameter group.",
    },
    HelpEntry {
        startup: "Enter opens the selected parameter group",
        overlay: "In first F2 page: Enter opens the selected group parameter list",
        binding: "Enter",
        explanation: "In the first F2 page, open the selected group parameter list.",
    },
    HelpEntry {
        startup: "Up/Down selects a control in the compact and list pages",
        overlay: "In F2 compact or list page: Up / Down select control",
        binding: "Up / Down",
        explanation: "In the F2 compact or list page, select a control.",
    },
    HelpEntry {
        startup: "second F2 press opens compact, third opens the full parameter list",
        overlay: "In F2 page: Second F2 press opens compact controls, third press opens the full list",
        binding: "F2",
        explanation: "In the F2 page, a second press opens compact controls and a third press opens the full parameter list.",
    },
    HelpEntry {
        startup: "Left/Right or Tab/Shift+Tab switch the active field",
        overlay: "In F2 compact or list page: Left / Right or Tab / Shift+Tab switch the active field",
        binding: "Left / Right or Tab / Shift+Tab",
        explanation: "In the F2 compact or list page, switch the active field.",
    },
    HelpEntry {
        startup: "Ctrl+Up/Down adjust the active field",
        overlay: "In F2 compact or list page: Ctrl + Up / Down adjust the active field",
        binding: "Ctrl + Up / Down",
        explanation: "In the F2 compact or list page, adjust the active field.",
    },
    HelpEntry {
        startup: "L toggles the selected parameter LFO when supported",
        overlay: "In F2 compact or list page: L toggles the selected parameter LFO when supported",
        binding: "L",
        explanation: "In the F2 compact or list page, toggle the selected parameter LFO when supported.",
    },
    HelpEntry {
        startup: "typing a number sets the active numeric field",
        overlay: "In F2 compact or list page: Type digits / . / , / - / + (for example 0.157) to set the active numeric field",
        binding: "Digits / . / , / - / +",
        explanation: "In the F2 compact or list page, set the active numeric field directly.",
    },
    HelpEntry {
        startup: "Backspace erases typed F2 input",
        overlay: "In F2 compact or list page: Backspace erases the typed numeric input",
        binding: "Backspace",
        explanation: "In the F2 compact or list page, erase the typed numeric input.",
    },
    HelpEntry {
        startup: "Shift is coarse",
        overlay: "Shift: Coarse F2 adjustment",
        binding: "Shift",
        explanation: "In the F2 compact or list page, use coarse adjustment.",
    },
    HelpEntry {
        startup: "Alt is fine",
        overlay: "Alt: Fine F2 adjustment",
        binding: "Alt",
        explanation: "In the F2 compact or list page, use fine adjustment.",
    },
    HelpEntry {
        startup: "Enter confirms typed F2 input or toggles the selected shader effect",
        overlay: "In F2 compact or list page: Enter confirms numeric input or toggles the selected shader effect",
        binding: "Enter",
        explanation: "In the F2 compact or list page, confirm typed numeric input or toggle the selected shader effect when no numeric input is pending.",
    },
    HelpEntry {
        startup: "Shift+Enter opens the F2 reset confirmation",
        overlay: "Shift + Enter: Choose reset source (cancel / config.toml / last loaded preset)",
        binding: "Shift + Enter",
        explanation: "In any F2 page, confirm whether to cancel or reset all F2 controls from config.toml or the last loaded preset.",
    },
];

const PRESET_HELP: [HelpEntry; 1] = [HelpEntry {
    startup: "scene preset page supports full and partial loads/saves, free, and collision resolution",
    overlay: "In preset page: 00-99 full load; O/E/P + slot partial load; S + slot full save; S + O/E/P + slot partial save; Del free",
    binding: "00-99 / O,E,P + slot / S + slot / S + O,E,P + slot / Del",
    explanation: "In the preset page, load or save full scenes or only object structure, post effects, or non-effect parameters; Del frees a slot.",
}];

const SCENE_HELP: [HelpEntry; 26] = [
    HelpEntry {
        startup: "Arrow Up/Down pitch camera",
        overlay: "Arrow Up / Down: Pitch camera",
        binding: "Arrow Up / Down",
        explanation: "Pitch camera.",
    },
    HelpEntry {
        startup: "Arrow Left/Right yaw camera",
        overlay: "Arrow Left / Right: Yaw camera",
        binding: "Arrow Left / Right",
        explanation: "Yaw camera.",
    },
    HelpEntry {
        startup: "Q/E roll camera",
        overlay: "Q / E: Roll camera",
        binding: "Q / E",
        explanation: "Roll camera.",
    },
    HelpEntry {
        startup: "W/S zoom",
        overlay: "W / S: Zoom in / out",
        binding: "W / S",
        explanation: "Zoom in or out.",
    },
    HelpEntry {
        startup: "Backspace stops camera rotation",
        overlay: "Backspace: Stop camera rotation momentum",
        binding: "Backspace",
        explanation: "Stop camera rotation momentum.",
    },
    HelpEntry {
        startup: "hold Space to add objects",
        overlay: "Space: Add shapes using the current add mode (hold to repeat)",
        binding: "Space",
        explanation: "Add shapes using the current add mode, and hold to repeat.",
    },
    HelpEntry {
        startup: "Ctrl+Space cycles add mode",
        overlay: "Ctrl + Space: Cycle add mode (single / fill current level)",
        binding: "Ctrl + Space",
        explanation: "Cycle add mode between single object and fill current level.",
    },
    HelpEntry {
        startup: "G cycles spawn placement mode",
        overlay: "G: Cycle spawn placement mode (vertex / edge / face)",
        binding: "G",
        explanation: "Cycle spawn placement mode between vertex, edge, and face.",
    },
    HelpEntry {
        startup: "D toggles the spawn debug wireframe",
        overlay: "D: Toggle the spawn parent / latest child debug wireframe",
        binding: "D",
        explanation: "Toggle an unoccluded red wireframe over the current spawn parent and latest child.",
    },
    HelpEntry {
        startup: "H rewinds the single-spawn frontier to the root",
        overlay: "H: Rewind the single-spawn frontier to the root",
        binding: "H",
        explanation: "Rewind the single-spawn frontier so reactivated root attachments are considered first.",
    },
    HelpEntry {
        startup: "R reset scene",
        overlay: "R: Reset to the selected shape as root",
        binding: "R",
        explanation: "Reset to the selected shape as root.",
    },
    HelpEntry {
        startup: "1 selects cube",
        overlay: "1: Select cube",
        binding: "1",
        explanation: "Select cube.",
    },
    HelpEntry {
        startup: "2 selects tetrahedron",
        overlay: "2: Select tetrahedron",
        binding: "2",
        explanation: "Select tetrahedron.",
    },
    HelpEntry {
        startup: "3 selects octahedron",
        overlay: "3: Select octahedron",
        binding: "3",
        explanation: "Select octahedron.",
    },
    HelpEntry {
        startup: "4 selects dodecahedron",
        overlay: "4: Select dodecahedron",
        binding: "4",
        explanation: "Select dodecahedron.",
    },
    HelpEntry {
        startup: "F12 screenshot",
        overlay: "F12: Save a screenshot",
        binding: "F12",
        explanation: "Save a screenshot.",
    },
    HelpEntry {
        startup: "hold -/+ to adjust child scale ratio",
        overlay: "- / +: Adjust child scale ratio (hold to repeat)",
        binding: "- / +",
        explanation: "Adjust child scale ratio, and hold to repeat.",
    },
    HelpEntry {
        startup: "hold O/P to adjust opacity",
        overlay: "O / P: Adjust global opacity (hold to repeat)",
        binding: "O / P",
        explanation: "Adjust global opacity in 1% steps, and hold to repeat.",
    },
    HelpEntry {
        startup: "I reset opacity",
        overlay: "I: Reset global opacity",
        binding: "I",
        explanation: "Reset global opacity.",
    },
    HelpEntry {
        startup: "hold [/] to adjust child twist",
        overlay: "[ / ]: Adjust child twist angle (hold to repeat)",
        binding: "[ / ]",
        explanation: "Adjust child twist angle, and hold to repeat.",
    },
    HelpEntry {
        startup: "hold Z/X to adjust child offset",
        overlay: "Z / X: Adjust child outward offset (hold to repeat)",
        binding: "Z / X",
        explanation: "Adjust child outward offset, and hold to repeat.",
    },
    HelpEntry {
        startup: "hold V/B to adjust spawn exclusion probability",
        overlay: "V / B: Adjust spawn exclusion probability (hold to repeat)",
        binding: "V / B",
        explanation: "Adjust spawn exclusion probability, and hold to repeat.",
    },
    HelpEntry {
        startup: "hold ,/. to adjust single-spawn attachment capacity",
        overlay: ", / .: Adjust single-spawn attachment capacity (hold to repeat)",
        binding: ", / .",
        explanation: "Adjust the total number of single-mode children allowed on each attachment, and hold to repeat.",
    },
    HelpEntry {
        startup: "C resets child outward offset",
        overlay: "C: Reset child outward offset",
        binding: "C",
        explanation: "Reset child outward offset.",
    },
    HelpEntry {
        startup: "N resets spawn exclusion probability",
        overlay: "N: Reset spawn exclusion probability",
        binding: "N",
        explanation: "Reset spawn exclusion probability.",
    },
    HelpEntry {
        startup: "T resets child twist angle",
        overlay: "T: Reset child twist angle",
        binding: "T",
        explanation: "Reset child twist angle.",
    },
];

pub(crate) fn startup_controls_message() -> String {
    startup_message("Controls", &[&TOP_LEVEL_HELP, &SCENE_HELP])
}

pub(crate) fn startup_fx_message() -> String {
    startup_message("F2 page", &[&FX_HELP])
}

#[cfg(test)]
pub(crate) fn overlay_controls_text(font_status_line: &str) -> String {
    let mut lines = Vec::new();
    append_overlay_lines(&mut lines, &TOP_LEVEL_HELP);
    append_overlay_lines(&mut lines, &FX_HELP);
    append_overlay_lines(&mut lines, &PRESET_HELP);
    append_overlay_lines(&mut lines, &SCENE_HELP);
    lines.push(String::new());
    lines.push(font_status_line.to_string());
    lines.join("\n")
}

pub(crate) fn overlay_help_entries() -> impl Iterator<Item = &'static HelpEntry> {
    TOP_LEVEL_HELP
        .iter()
        .chain(FX_HELP.iter())
        .chain(PRESET_HELP.iter())
        .chain(SCENE_HELP.iter())
}

fn startup_message(prefix: &str, groups: &[&[HelpEntry]]) -> String {
    let fragments = groups
        .iter()
        .flat_map(|entries| entries.iter().map(|entry| entry.startup))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{prefix}: {fragments}")
}

#[cfg(test)]
fn append_overlay_lines(lines: &mut Vec<String>, entries: &[HelpEntry]) {
    lines.extend(entries.iter().map(|entry| entry.overlay.to_string()));
}
