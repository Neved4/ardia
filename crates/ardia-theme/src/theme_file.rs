use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use serde_json::Value;

use crate::color::RgbaColor;
use crate::tokens::{self, ColorRoles};

pub const THEME_KEYS: [&str; 6] = ["dark", "light", "type", "metrics", "layout", "icons"];
pub const COLOR_RULE: &str = "a colour (#RGB, #RRGGBB, #RRGGBBAA, or rgb or rgba with r, g, b from 0 to 255 and a from 0 to 1)";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RoleValue {
    Color(RgbaColor),
    Pair([RgbaColor; 2]),
    Number(f32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThemeRoles {
    pub dark: Vec<(String, RoleValue)>,
    pub light: Vec<(String, RoleValue)>,
    pub look: Option<crate::theme_look::ThemeLook>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedTheme {
    pub roles: Option<ThemeRoles>,
    pub look: Option<crate::theme_look::ThemeLook>,
    pub problems: Vec<String>,
}

enum Slot<'a> {
    Color(&'a mut RgbaColor),
    Pair(&'a mut [RgbaColor; 2]),
    Number(&'a mut f32, f32, f32),
}

fn slot<'a>(roles: &'a mut ColorRoles, name: &str) -> Option<Slot<'a>> {
    Some(match name {
        "grain" => Slot::Number(&mut roles.grain, 0.0, 1.0),
        "panelShadowOpacity" => Slot::Number(&mut roles.panel_shadow_opacity, 0.0, 1.0),
        "tabSelectedShadowRadius" => {
            Slot::Number(&mut roles.tab_selected_shadow_radius, 0.0, 100.0)
        }
        "tabSelectedBorder" => Slot::Pair(&mut roles.tab_selected_border),
        "card" => Slot::Color(&mut roles.card),
        "cardEdge" => Slot::Color(&mut roles.card_edge),
        "divider" => Slot::Color(&mut roles.divider),
        "textPrimary" => Slot::Color(&mut roles.text_primary),
        "textTab" => Slot::Color(&mut roles.text_tab),
        "textSecondary" => Slot::Color(&mut roles.text_secondary),
        "textTertiary" => Slot::Color(&mut roles.text_tertiary),
        "icon" => Slot::Color(&mut roles.icon),
        "iconDisabled" => Slot::Color(&mut roles.icon_disabled),
        "mark" => Slot::Color(&mut roles.mark),
        "tabHover" => Slot::Color(&mut roles.tab_hover),
        "tabPressed" => Slot::Color(&mut roles.tab_pressed),
        "tabSelected" => Slot::Color(&mut roles.tab_selected),
        "tabSelectedText" => Slot::Color(&mut roles.tab_selected_text),
        "tabSelectedShadow" => Slot::Color(&mut roles.tab_selected_shadow),
        "pinnedResting" => Slot::Color(&mut roles.pinned_resting),
        "pinnedRestingStroke" => Slot::Color(&mut roles.pinned_resting_stroke),
        "pinnedSelectedFill" => Slot::Color(&mut roles.pinned_selected_fill),
        "pinnedSelectedRim" => Slot::Color(&mut roles.pinned_selected_rim),
        "pinnedSelectedOutline" => Slot::Color(&mut roles.pinned_selected_outline),
        "toolbarHover" => Slot::Color(&mut roles.toolbar_hover),
        "toolbarPressed" => Slot::Color(&mut roles.toolbar_pressed),
        "urlPill" => Slot::Color(&mut roles.url_pill),
        "panel" => Slot::Color(&mut roles.panel),
        "panelBorder" => Slot::Color(&mut roles.panel_border),
        "scrim" => Slot::Color(&mut roles.scrim),
        "rowSelected" => Slot::Color(&mut roles.row_selected),
        "rowHover" => Slot::Color(&mut roles.row_hover),
        "commandBarSelected" => Slot::Color(&mut roles.command_bar_selected),
        "commandBarHover" => Slot::Color(&mut roles.command_bar_hover),
        "selection" => Slot::Color(&mut roles.selection),
        "placeholder" => Slot::Color(&mut roles.placeholder),
        "chipBorder" => Slot::Color(&mut roles.chip_border),
        "chipText" => Slot::Color(&mut roles.chip_text),
        "goButton" => Slot::Color(&mut roles.go_button),
        "goButtonHover" => Slot::Color(&mut roles.go_button_hover),
        "goButtonPressed" => Slot::Color(&mut roles.go_button_pressed),
        "goButtonIdle" => Slot::Color(&mut roles.go_button_idle),
        "ntpBarSolid" => Slot::Color(&mut roles.ntp_bar_solid),
        "ntpBarBorder" => Slot::Color(&mut roles.ntp_bar_border),
        "accent" => Slot::Color(&mut roles.accent),
        "faviconTile" => Slot::Color(&mut roles.favicon_tile),
        "dropZoneFill" => Slot::Color(&mut roles.drop_zone_fill),
        "popoverFill" => Slot::Color(&mut roles.popover_fill),
        "popoverTint" => Slot::Color(&mut roles.popover_tint),
        "popoverBorder" => Slot::Color(&mut roles.popover_border),
        "popoverRowPressed" => Slot::Color(&mut roles.popover_row_pressed),
        "promptFill" => Slot::Color(&mut roles.prompt_fill),
        "promptFillHover" => Slot::Color(&mut roles.prompt_fill_hover),
        "promptFillPressed" => Slot::Color(&mut roles.prompt_fill_pressed),
        "toggleOff" => Slot::Color(&mut roles.toggle_off),
        "tooltipFill" => Slot::Color(&mut roles.tooltip_fill),
        "tooltipRing" => Slot::Color(&mut roles.tooltip_ring),
        "tooltipText" => Slot::Color(&mut roles.tooltip_text),
        "onPrimary" => Slot::Color(&mut roles.on_primary),
        "ringRadioFill" => Slot::Color(&mut roles.ring_radio_fill),
        "ringRadioBorder" => Slot::Color(&mut roles.ring_radio_border),
        "ringRadioOn" => Slot::Color(&mut roles.ring_radio_on),
        "hudCloseFill" => Slot::Color(&mut roles.hud_close_fill),
        "hudCloseHover" => Slot::Color(&mut roles.hud_close_hover),
        "hudCloseBorder" => Slot::Color(&mut roles.hud_close_border),
        "hudCloseGlyph" => Slot::Color(&mut roles.hud_close_glyph),
        "groupFill" => Slot::Color(&mut roles.group_fill),
        "groupBorder" => Slot::Color(&mut roles.group_border),
        "control" => Slot::Color(&mut roles.control),
        "controlHover" => Slot::Color(&mut roles.control_hover),
        "controlPressed" => Slot::Color(&mut roles.control_pressed),
        "controlBorder" => Slot::Color(&mut roles.control_border),
        "field" => Slot::Color(&mut roles.field),
        "fieldBorder" => Slot::Color(&mut roles.field_border),
        "switchOff" => Slot::Color(&mut roles.switch_off),
        "knobBorder" => Slot::Color(&mut roles.knob_border),
        "formAccent" => Slot::Color(&mut roles.form_accent),
        "formAccentPressed" => Slot::Color(&mut roles.form_accent_pressed),
        "onAccent" => Slot::Color(&mut roles.on_accent),
        "destructive" => Slot::Color(&mut roles.destructive),
        "warning" => Slot::Color(&mut roles.warning),
        "success" => Slot::Color(&mut roles.success),
        "searchFlash" => Slot::Color(&mut roles.search_flash),
        "badgeFill" => Slot::Color(&mut roles.badge_fill),
        "chipFill" => Slot::Color(&mut roles.chip_fill),
        "progressTrack" => Slot::Color(&mut roles.progress_track),
        "toastFill" => Slot::Color(&mut roles.toast_fill),
        _ => return None,
    })
}

fn channel(text: &str) -> Option<u8> {
    let text = text.trim();
    let canonical = text == "0" || (!text.starts_with('0') && text.len() <= 3);
    if !canonical || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u16>()
        .ok()
        .filter(|v| *v <= 255)
        .map(|v| v as u8)
}

fn alpha(text: &str) -> Option<f32> {
    let text = text.trim();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let valid = match text {
        "0" | "1" => true,
        _ => match text.split_once('.') {
            Some(("" | "0", fraction)) => digits(fraction),
            Some(("1", zeros)) => !zeros.is_empty() && zeros.bytes().all(|b| b == b'0'),
            _ => false,
        },
    };
    valid.then(|| text.parse::<f32>().ok()).flatten()
}

fn hex_digits(text: &str) -> Option<Vec<u8>> {
    text.chars()
        .map(|c| c.to_digit(16).map(|d| d as u8))
        .collect()
}

pub fn theme_color(value: &Value) -> Option<RgbaColor> {
    let text = value.as_str()?;
    if let Some(hex) = text.strip_prefix('#') {
        let d = hex_digits(hex)?;
        let pair = |i: usize| d[i] * 16 + d[i + 1];
        return match d.len() {
            3 => Some(RgbaColor::rgba8(d[0] * 17, d[1] * 17, d[2] * 17, 1.0)),
            6 => Some(RgbaColor::rgba8(pair(0), pair(2), pair(4), 1.0)),
            8 => Some(RgbaColor::rgba8(
                pair(0),
                pair(2),
                pair(4),
                f32::from(pair(6)) / 255.0,
            )),
            _ => None,
        };
    }
    let (open, parts) = if let Some(rest) = text.strip_prefix("rgba(") {
        (4, rest.strip_suffix(')')?)
    } else {
        (3, text.strip_prefix("rgb(")?.strip_suffix(')')?)
    };
    let parts: Vec<&str> = parts.split(',').collect();
    if parts.len() != open {
        return None;
    }
    let [r, g, b] = [channel(parts[0])?, channel(parts[1])?, channel(parts[2])?];
    let a = match parts.get(3) {
        Some(a) => (alpha(a)? * 255.0).round() / 255.0,
        None => 1.0,
    };
    Some(RgbaColor::rgba8(r, g, b, a))
}

fn checked(roles: &mut ColorRoles, name: &str, value: &Value) -> Result<RoleValue, String> {
    match slot(roles, name) {
        None => Err("isn't a colour role".into()),
        Some(Slot::Color(_)) => theme_color(value)
            .map(RoleValue::Color)
            .ok_or_else(|| format!("must be {COLOR_RULE}")),
        Some(Slot::Pair(_)) => value
            .as_array()
            .filter(|pair| pair.len() == 2)
            .and_then(|pair| Some([theme_color(&pair[0])?, theme_color(&pair[1])?]))
            .map(RoleValue::Pair)
            .ok_or_else(|| format!("must be two colours, each {COLOR_RULE}")),
        Some(Slot::Number(_, min, max)) => value
            .as_f64()
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v >= min && *v <= max)
            .map(RoleValue::Number)
            .ok_or_else(|| format!("must be a number from {min} to {max}")),
    }
}

pub fn parse_theme_file(file: &str, text: &str) -> ParsedTheme {
    let doc: Value = match serde_json::from_str(text) {
        Ok(doc) => doc,
        Err(error) => {
            return ParsedTheme {
                roles: None,
                look: None,
                problems: vec![format!("{file}: isn't valid JSON ({error})")],
            };
        }
    };
    let Some(fields) = doc.as_object() else {
        return ParsedTheme {
            roles: None,
            look: None,
            problems: vec![format!("{file}: must be an object")],
        };
    };
    let mut problems = Vec::new();
    for key in fields.keys() {
        if key != "$schema" && !THEME_KEYS.contains(&key.as_str()) {
            problems.push(format!(
                "{file}: {key} isn't a theme key ({})",
                THEME_KEYS.join(", ")
            ));
        }
    }
    let mut roles = ThemeRoles::default();
    for (mode, dark) in [("dark", true), ("light", false)] {
        let Some(given) = fields.get(mode) else {
            continue;
        };
        let Some(given) = given.as_object() else {
            problems.push(format!("{file}: {mode} must be an object of colour roles"));
            continue;
        };
        let mut scratch = *tokens::roles(dark);
        for (role, value) in given {
            match checked(&mut scratch, role, value) {
                Ok(value) => {
                    let list = if dark {
                        &mut roles.dark
                    } else {
                        &mut roles.light
                    };
                    list.push((role.clone(), value));
                }
                Err(rule) => problems.push(format!("{file}: {mode}.{role} {rule}")),
            }
        }
    }
    let look = crate::theme_look::parse_look(file, fields, &mut problems);
    roles.look = look.clone();
    ParsedTheme {
        roles: Some(roles),
        look,
        problems,
    }
}

pub fn themed_roles(dark: bool, theme: &ThemeRoles) -> ColorRoles {
    let mut roles = *tokens::roles(dark);
    let given = if dark { &theme.dark } else { &theme.light };
    for (name, value) in given {
        match (slot(&mut roles, name), value) {
            (Some(Slot::Color(at)), RoleValue::Color(color)) => *at = *color,
            (Some(Slot::Pair(at)), RoleValue::Pair(pair)) => *at = *pair,
            (Some(Slot::Number(at, _, _)), RoleValue::Number(n)) => *at = *n,
            _ => {}
        }
    }
    roles
}

struct Base {
    theme: ThemeRoles,
    palettes: [ColorRoles; 2],
}

static BASE: RwLock<Option<Arc<Base>>> = RwLock::new(None);
static REVISION: AtomicU64 = AtomicU64::new(0);

fn usable_theme(theme: Option<ThemeRoles>) -> Option<ThemeRoles> {
    theme
        .map(|t| ThemeRoles { look: None, ..t })
        .filter(|t| !t.dark.is_empty() || !t.light.is_empty())
}

fn based_on(theme: ThemeRoles) -> Arc<Base> {
    Arc::new(Base {
        palettes: [themed_roles(false, &theme), themed_roles(true, &theme)],
        theme,
    })
}

pub fn set_base_theme(theme: Option<ThemeRoles>) -> bool {
    let theme = usable_theme(theme);
    let mut base = BASE
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if base.as_ref().map(|b| &b.theme) == theme.as_ref() {
        return false;
    }
    *base = theme.map(based_on);
    REVISION.fetch_add(1, Ordering::SeqCst);
    true
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static BASE_HERE: std::cell::RefCell<Vec<Option<Arc<Base>>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(any(test, feature = "test-hooks"))]
#[must_use = "this thread's base theme returns to the shared one when this guard drops"]
pub struct BaseThemeHere {
    depth: usize,
}

#[cfg(any(test, feature = "test-hooks"))]
impl Drop for BaseThemeHere {
    fn drop(&mut self) {
        let _ = BASE_HERE.try_with(|here| here.borrow_mut().truncate(self.depth));
        REVISION.fetch_add(1, Ordering::SeqCst);
    }
}

#[cfg(any(test, feature = "test-hooks"))]
pub fn base_theme_here(theme: Option<ThemeRoles>) -> BaseThemeHere {
    let base = usable_theme(theme).map(based_on);
    let depth = BASE_HERE.with(|here| {
        let mut here = here.borrow_mut();
        here.push(base);
        here.len() - 1
    });
    REVISION.fetch_add(1, Ordering::SeqCst);
    BaseThemeHere { depth }
}

pub fn bump_revision() {
    REVISION.fetch_add(1, Ordering::SeqCst);
}

pub fn revision() -> u64 {
    REVISION.load(Ordering::SeqCst)
}

pub fn base_roles(dark: bool) -> ColorRoles {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(here) = BASE_HERE.with(|here| here.borrow().last().cloned()) {
        return match here {
            Some(base) => base.palettes[usize::from(dark)],
            None => *tokens::roles(dark),
        };
    }
    let base = BASE.read().unwrap_or_else(|poisoned| poisoned.into_inner());
    match base.as_ref() {
        Some(base) => base.palettes[usize::from(dark)],
        None => *tokens::roles(dark),
    }
}

pub const ROLE_NAMES: &[&str] = &[
    "grain",
    "card",
    "cardEdge",
    "divider",
    "textPrimary",
    "textTab",
    "textSecondary",
    "textTertiary",
    "icon",
    "iconDisabled",
    "mark",
    "tabHover",
    "tabPressed",
    "tabSelected",
    "tabSelectedText",
    "tabSelectedBorder",
    "tabSelectedShadow",
    "tabSelectedShadowRadius",
    "pinnedResting",
    "pinnedRestingStroke",
    "pinnedSelectedFill",
    "pinnedSelectedRim",
    "pinnedSelectedOutline",
    "toolbarHover",
    "toolbarPressed",
    "urlPill",
    "panel",
    "panelBorder",
    "panelShadowOpacity",
    "scrim",
    "rowSelected",
    "rowHover",
    "commandBarSelected",
    "commandBarHover",
    "selection",
    "placeholder",
    "chipBorder",
    "chipText",
    "goButton",
    "goButtonHover",
    "goButtonPressed",
    "goButtonIdle",
    "ntpBarSolid",
    "ntpBarBorder",
    "accent",
    "faviconTile",
    "dropZoneFill",
    "popoverFill",
    "popoverTint",
    "popoverBorder",
    "popoverRowPressed",
    "promptFill",
    "promptFillHover",
    "promptFillPressed",
    "toggleOff",
    "tooltipFill",
    "tooltipRing",
    "tooltipText",
    "onPrimary",
    "ringRadioFill",
    "ringRadioBorder",
    "ringRadioOn",
    "hudCloseFill",
    "hudCloseHover",
    "hudCloseBorder",
    "hudCloseGlyph",
    "groupFill",
    "groupBorder",
    "control",
    "controlHover",
    "controlPressed",
    "controlBorder",
    "field",
    "fieldBorder",
    "switchOff",
    "knobBorder",
    "formAccent",
    "formAccentPressed",
    "onAccent",
    "destructive",
    "warning",
    "success",
    "searchFlash",
    "badgeFill",
    "chipFill",
    "progressTrack",
    "toastFill",
];

fn css_color(color: RgbaColor) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let alpha = byte(color.a);
    let rgb = format!(
        "#{:02X}{:02X}{:02X}",
        byte(color.r),
        byte(color.g),
        byte(color.b)
    );
    if alpha == 255 {
        rgb
    } else {
        format!("{rgb}{alpha:02X}")
    }
}

fn css_name(role: &str) -> String {
    let mut out = String::from("--ardia-");
    for c in role.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else if c.is_ascii_alphanumeric() || c == '-' {
            out.push(c);
        }
    }
    out
}

pub fn css_roles(roles: &ColorRoles) -> Vec<(String, String)> {
    let mut scratch = *roles;
    let mut out: Vec<(String, String)> = Vec::new();
    for name in ROLE_NAMES {
        let value = match slot(&mut scratch, name) {
            Some(Slot::Color(color)) => css_color(*color),
            Some(Slot::Number(number, _, _)) if number.is_finite() => number.to_string(),
            _ => continue,
        };
        out.push((css_name(name), value));
    }
    out.push((css_name("background"), css_color(roles.card)));
    out.push((css_name("text"), css_color(roles.text_primary)));
    out
}

pub fn plugin_page_css(roles: &ColorRoles) -> String {
    let scheme = if roles.dark { "dark" } else { "light" };
    let fallback = |role: &str, system: &str| format!("var({}, {system})", css_name(role));
    let mut lines = vec![":root {".to_owned(), format!("  color-scheme: {scheme};")];
    lines.extend(
        css_roles(roles)
            .into_iter()
            .map(|(name, value)| format!("  {name}: {value};")),
    );
    lines.push("}".to_owned());
    lines.push("*, *::before, *::after { box-sizing: border-box; }".to_owned());
    lines.push(format!(
        "html, body {{ margin: 0; padding: 0; background: {}; color: {}; }}",
        fallback("background", "Canvas"),
        fallback("text", "CanvasText")
    ));
    lines.push(
        "body { font: 13px/1.4 -apple-system, BlinkMacSystemFont, system-ui, sans-serif; -webkit-font-smoothing: antialiased; }"
            .to_owned(),
    );
    lines.push(format!(
        "a {{ color: {}; }}",
        fallback("accent", "LinkText")
    ));
    lines.push(format!(
        "::selection {{ background: {}; }}",
        fallback("selection", "Highlight")
    ));
    lines.push(String::new());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_base_theme_set_here_is_seen_only_on_this_thread_until_its_guard_drops() {
        let glyph = |color: &str| {
            parse_theme_file(
                "t.json",
                &format!(
                    r##"{{"dark":{{"hudCloseGlyph":"{color}"}},"light":{{"hudCloseGlyph":"{color}"}}}}"##
                ),
            )
            .roles
        };
        let shared = base_roles(true);
        let outer = base_theme_here(glyph("#123456"));
        let outer_roles = base_roles(true);
        assert_ne!(outer_roles, shared);
        assert_eq!(
            std::thread::spawn(|| base_roles(true)).join().unwrap(),
            shared
        );
        let inner = base_theme_here(glyph("#654321"));
        assert_ne!(base_roles(true), outer_roles);
        drop(outer);
        assert_eq!(base_roles(true), shared);
        drop(inner);
        assert_eq!(base_roles(true), shared);
    }

    #[test]
    fn colours_follow_the_old_theme_file_rules() {
        let c = |v: Value| theme_color(&v);
        assert_eq!(
            c(json!("#abc")),
            Some(RgbaColor::rgba8(0xAA, 0xBB, 0xCC, 1.0))
        );
        assert_eq!(
            c(json!("#88C0D0")),
            Some(RgbaColor::rgba8(0x88, 0xC0, 0xD0, 1.0))
        );
        assert_eq!(
            c(json!("#00000080")),
            Some(RgbaColor::rgba8(0, 0, 0, 128.0 / 255.0))
        );
        assert_eq!(
            c(json!("rgb(1, 2,3)")),
            Some(RgbaColor::rgba8(1, 2, 3, 1.0))
        );
        assert_eq!(
            c(json!("rgba(255,0,0,.5)")),
            Some(RgbaColor::rgba8(255, 0, 0, 128.0 / 255.0))
        );
        for bad in [
            json!("#abcd"),
            json!("red"),
            json!("rgb(256,0,0)"),
            json!("rgb(01,0,0)"),
            json!("rgba(0,0,0,1.5)"),
            json!("rgb(0,0,0,1)"),
            json!(3),
        ] {
            assert_eq!(c(bad.clone()), None, "{bad}");
        }
    }

    #[test]
    fn a_theme_file_keeps_what_is_valid_and_names_each_problem() {
        let parsed = parse_theme_file(
            "themes/nord.json",
            r##"{"$schema":"x","dark":{"accent":"#88C0D0","textPrimary":"nope","grain":2,"tabSelectedBorder":["#fff","#000"],"glow":"#fff","dark":false},"light":{"panel":"#ECEFF4"},"metrics":{},"colors":{}}"##,
        );
        let roles = parsed.roles.expect("roles");
        assert_eq!(
            roles.dark,
            vec![
                (
                    "accent".into(),
                    RoleValue::Color(RgbaColor::rgba8(0x88, 0xC0, 0xD0, 1.0))
                ),
                (
                    "tabSelectedBorder".into(),
                    RoleValue::Pair([RgbaColor::WHITE, RgbaColor::rgba8(0, 0, 0, 1.0)])
                ),
            ]
        );
        assert_eq!(roles.light.len(), 1);
        assert_eq!(
            parsed.problems,
            vec![
                "themes/nord.json: colors isn't a theme key (dark, light, type, metrics, layout, icons)".to_owned(),
                format!("themes/nord.json: dark.textPrimary must be {COLOR_RULE}"),
                "themes/nord.json: dark.grain must be a number from 0 to 1".to_owned(),
                "themes/nord.json: dark.glow isn't a colour role".to_owned(),
                "themes/nord.json: dark.dark isn't a colour role".to_owned(),
            ]
        );
        assert!(parse_theme_file("t.json", "{").roles.is_none());
        assert!(parse_theme_file("t.json", "[]").roles.is_none());
    }

    #[test]
    fn the_base_palette_takes_the_file_roles_and_counts_a_revision() {
        let accent = RgbaColor::rgba8(1, 2, 3, 1.0);
        let theme = ThemeRoles {
            dark: vec![("accent".into(), RoleValue::Color(accent))],
            light: Vec::new(),
            look: None,
        };
        let themed = themed_roles(true, &theme);
        assert_eq!(themed.accent, accent);
        assert_eq!(themed.card, tokens::DARK.card);
        assert_eq!(themed_roles(false, &theme), tokens::LIGHT);
    }

    #[test]
    fn plugin_pages_get_the_old_css_tokens() {
        let css = plugin_page_css(&tokens::DARK);
        assert!(css.starts_with(":root {\n  color-scheme: dark;\n"));
        assert!(css.contains("  --ardia-text-primary: #FFFFFF;\n"));
        assert!(css.contains("  --ardia-background: #12121280;\n"));
        assert!(css.contains("  --ardia-tab-selected-shadow-radius: 15;\n"));
        assert!(!css.contains("--ardia-tab-selected-border:"));
        assert!(css.contains(
            "html, body { margin: 0; padding: 0; background: var(--ardia-background, Canvas); color: var(--ardia-text, CanvasText); }"
        ));
        assert!(css.contains("a { color: var(--ardia-accent, LinkText); }"));
        assert!(css.ends_with("::selection { background: var(--ardia-selection, Highlight); }\n"));
        assert!(plugin_page_css(&tokens::LIGHT).contains("color-scheme: light;"));
        assert_eq!(ROLE_NAMES.len(), css_roles(&tokens::DARK).len() - 1);
    }
    fn channel_spec(text: &str) -> Option<u8> {
        let trimmed = text.trim();
        let value: u8 = trimmed.parse().ok()?;
        (value.to_string() == trimmed).then_some(value)
    }

    fn alpha_spec(text: &str) -> Option<f32> {
        let trimmed = text.trim();
        let (whole, fraction) = match trimmed.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (trimmed, None),
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let accepted = match (whole, fraction) {
            ("0" | "1", None) => true,
            ("" | "0", Some(fraction)) => digits(fraction),
            ("1", Some(fraction)) => !fraction.is_empty() && fraction.bytes().all(|b| b == b'0'),
            _ => false,
        };
        accepted.then(|| trimmed.parse::<f32>().ok()).flatten()
    }

    fn strings_up_to(length: usize, alphabet: &[char]) -> Vec<String> {
        let mut all = vec![String::new()];
        let mut layer = vec![String::new()];
        for _ in 0..length {
            layer = layer
                .iter()
                .flat_map(|prefix| alphabet.iter().map(move |c| format!("{prefix}{c}")))
                .collect();
            all.extend(layer.iter().cloned());
        }
        all
    }

    #[test]
    fn channel_and_alpha_text_match_their_spec_on_every_short_string() {
        let channels = strings_up_to(
            4,
            &[
                '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ' ', '+', '-', 'a',
            ],
        );
        for text in &channels {
            assert_eq!(channel(text), channel_spec(text), "channel {text:?}");
        }
        for value in 0..=255u8 {
            assert_eq!(channel(&value.to_string()), Some(value));
        }
        let alphas = strings_up_to(5, &['0', '1', '.', '5', 'e', '+', '-', ' ']);
        for text in &alphas {
            assert_eq!(alpha(text), alpha_spec(text), "alpha {text:?}");
        }
    }

    #[test]
    fn eight_digit_colours_round_trip_through_css_for_every_byte_of_every_channel() {
        for value in 0..=255u8 {
            for position in 0..4 {
                let mut bytes = [0x37u8, 0x9B, 0xE0, 0x80];
                bytes[position] = value;
                let text = format!(
                    "#{:02X}{:02X}{:02X}{:02X}",
                    bytes[0], bytes[1], bytes[2], bytes[3]
                );
                let parsed = theme_color(&json!(text)).expect("a colour");
                let expected = if bytes[3] == 255 {
                    format!("#{:02X}{:02X}{:02X}", bytes[0], bytes[1], bytes[2])
                } else {
                    text.clone()
                };
                assert_eq!(css_color(parsed), expected, "{text}");
            }
        }
    }

    #[test]
    fn every_role_name_accepts_only_the_value_kind_its_slot_holds_in_both_modes() {
        let samples = [
            json!("#fff"),
            json!(0.5),
            json!(["#fff", "#000"]),
            json!("nope"),
            json!(250),
            json!(true),
            json!(null),
            json!({}),
        ];
        for role in ROLE_NAMES {
            let role: &str = role;
            let mut scratch = *tokens::roles(true);
            let kind = match slot(&mut scratch, role) {
                Some(Slot::Color(_)) => 0,
                Some(Slot::Number(..)) => 1,
                Some(Slot::Pair(_)) => 2,
                None => panic!("{role} isn't a slot"),
            };
            for mode in ["dark", "light"] {
                for sample in &samples {
                    let text = format!(r#"{{"{mode}":{{"{role}":{sample}}}}}"#);
                    let parsed = parse_theme_file("t.json", &text);
                    let roles = parsed.roles.expect("roles");
                    let list = if mode == "dark" {
                        &roles.dark
                    } else {
                        &roles.light
                    };
                    let accepted = match kind {
                        0 => sample == &json!("#fff"),
                        1 => sample == &json!(0.5),
                        _ => sample == &json!(["#fff", "#000"]),
                    };
                    let stored = list.iter().any(|(name, _)| name.as_str() == role);
                    let problems = parsed
                        .problems
                        .iter()
                        .filter(|p| p.contains(&format!("{mode}.{role} ")))
                        .count();
                    assert_eq!(stored, accepted, "{mode}.{role} = {sample}");
                    assert_eq!(problems, usize::from(!accepted), "{mode}.{role} = {sample}");
                }
            }
        }
    }

    #[test]
    fn css_names_are_unique_and_prefixed_for_every_role() {
        let mut seen = std::collections::BTreeSet::new();
        for name in ROLE_NAMES.iter().copied().chain(["background", "text"]) {
            let css = css_name(name);
            assert!(
                css.strip_prefix("--ardia-")
                    .is_some_and(|rest| !rest.is_empty()
                        && rest
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')),
                "{css}"
            );
            assert!(seen.insert(css), "{name} collides");
        }
    }

    #[test]
    #[ignore = "counterexample; repro: CARGO_TARGET_DIR=/tmp/ardia-inv.lAiZxo/target/profile-theme scripts/agent/run --as profile-theme -- cargo test -p ardia-theme theme_file::tests::counterexample_number_rules_are_checked_after_f32_rounding -- --ignored --exact"]
    fn counterexample_number_rules_are_checked_after_f32_rounding() {
        for text in [
            r#"{"dark":{"grain":1.00000001}}"#,
            r#"{"dark":{"grain":-1e-50}}"#,
        ] {
            let roles = parse_theme_file("t.json", text).roles.expect("roles");
            assert!(
                roles.dark.is_empty(),
                "{text} is outside 0 to 1 but was accepted"
            );
        }
    }

    #[test]
    #[ignore = "counterexample; repro: CARGO_TARGET_DIR=/tmp/ardia-inv.lAiZxo/target/profile-theme scripts/agent/run --as profile-theme -- cargo test -p ardia-theme theme_file::tests::counterexample_theme_file_and_colour_parsers_accept_the_same_text -- --ignored --exact"]
    fn counterexample_theme_file_and_colour_parsers_accept_the_same_text() {
        let texts = [
            "#abcd",
            "rgb(1.5,2,3)",
            "RGB(1,2,3)",
            "rgba(0,0,0,1.5)",
            "rgb(01,0,0)",
        ];
        let disagree: Vec<&str> = texts
            .into_iter()
            .filter(|text| theme_color(&json!(text)).is_some() != RgbaColor::parse(text).is_some())
            .collect();
        assert!(disagree.is_empty(), "{disagree:?}");
    }

    #[test]
    #[ignore = "counterexample; repro: CARGO_TARGET_DIR=/tmp/ardia-inv.lAiZxo/target/profile-theme scripts/agent/run --as profile-theme -- cargo test -p ardia-theme theme_file::tests::counterexample_an_outer_base_guard_drop_clears_a_live_inner_guard -- --ignored --exact"]
    fn counterexample_an_outer_base_guard_drop_clears_a_live_inner_guard() {
        let glyph = |color: &str| {
            parse_theme_file(
                "t.json",
                &format!(r##"{{"dark":{{"hudCloseGlyph":"{color}"}}}}"##),
            )
            .roles
        };
        let outer = base_theme_here(glyph("#123456"));
        let inner = base_theme_here(glyph("#654321"));
        let inner_roles = base_roles(true);
        drop(outer);
        assert_eq!(base_roles(true), inner_roles);
        drop(inner);
    }
}
