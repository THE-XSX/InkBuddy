use crate::render::{
    gray_paint, round_rect_path, INK, INK_MUTED, INK_SUB, PAPER, SURFACE, SURFACE_KEY,
};
use serde::Deserialize;
use std::sync::OnceLock;
use tiny_skia::{FillRule, LineCap, LineJoin, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/pet_assets_gen.rs"));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShapeWhen {
    #[default]
    Always,
    Idle,
    Knock,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PetShape {
    RoundRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        #[serde(default)]
        r: f32,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default)]
        when: ShapeWhen,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default)]
        when: ShapeWhen,
    },
    Ellipse {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default)]
        when: ShapeWhen,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default)]
        when: ShapeWhen,
    },
    Polygon {
        points: Vec<[f32; 2]>,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default)]
        when: ShapeWhen,
    },
    Path {
        d: String,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default)]
        when: ShapeWhen,
    },
}

fn default_stroke_w() -> f32 {
    3.8
}

fn default_knock_bob() -> f32 {
    4.0
}

fn default_hand() -> [f32; 2] {
    [56.0, 22.0]
}

#[derive(Debug, Clone)]
struct CompiledShape {
    path: Path,
    fill: Option<u8>,
    stroke: Option<(u8, f32)>,
    when: ShapeWhen,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PetAsset {
    pub id: String,
    pub name: String,
    #[serde(default = "default_knock_bob")]
    pub knock_bob: f32,
    #[serde(default = "default_hand")]
    pub hand: [f32; 2],
    pub shapes: Vec<PetShape>,
    #[serde(skip)]
    compiled: Vec<CompiledShape>,
}

fn compile_shape(shape: &PetShape) -> Option<CompiledShape> {
    match shape {
        PetShape::RoundRect { x, y, w, h, r, fill, stroke, stroke_width, when } => Some(CompiledShape {
            path: round_rect_path(*x, *y, *w, *h, *r)?,
            fill: resolve_color(fill.as_deref()),
            stroke: resolve_color(stroke.as_deref()).map(|c| (c, *stroke_width)),
            when: *when,
        }),
        PetShape::Circle { cx, cy, r, fill, stroke, stroke_width, when } => {
            let mut pb = PathBuilder::new();
            pb.push_circle(*cx, *cy, *r);
            Some(CompiledShape {
                path: pb.finish()?,
                fill: resolve_color(fill.as_deref()),
                stroke: resolve_color(stroke.as_deref()).map(|c| (c, *stroke_width)),
                when: *when,
            })
        }
        PetShape::Ellipse { cx, cy, rx, ry, fill, stroke, stroke_width, when } => {
            let rect = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0)?;
            Some(CompiledShape {
                path: PathBuilder::from_oval(rect)?,
                fill: resolve_color(fill.as_deref()),
                stroke: resolve_color(stroke.as_deref()).map(|c| (c, *stroke_width)),
                when: *when,
            })
        }
        PetShape::Line { x1, y1, x2, y2, stroke, stroke_width, when } => {
            let mut pb = PathBuilder::new();
            pb.move_to(*x1, *y1);
            pb.line_to(*x2, *y2);
            Some(CompiledShape {
                path: pb.finish()?,
                fill: None,
                stroke: resolve_color(stroke.as_deref()).or(Some(INK)).map(|c| (c, *stroke_width)),
                when: *when,
            })
        }
        PetShape::Polygon { points, fill, stroke, stroke_width, when } => {
            if points.len() < 3 {
                return None;
            }
            let mut pb = PathBuilder::new();
            pb.move_to(points[0][0], points[0][1]);
            for pt in &points[1..] {
                pb.line_to(pt[0], pt[1]);
            }
            pb.close();
            Some(CompiledShape {
                path: pb.finish()?,
                fill: resolve_color(fill.as_deref()),
                stroke: resolve_color(stroke.as_deref()).map(|c| (c, *stroke_width)),
                when: *when,
            })
        }
        PetShape::Path { d, fill, stroke, stroke_width, when } => Some(CompiledShape {
            path: build_svg_path(d, 0.0, 0.0)?,
            fill: resolve_color(fill.as_deref()),
            stroke: resolve_color(stroke.as_deref()).map(|c| (c, *stroke_width)),
            when: *when,
        }),
    }
}

static PET_REGISTRY: OnceLock<Vec<PetAsset>> = OnceLock::new();

fn load_registry() -> Vec<PetAsset> {
    generated::PET_ASSET_SOURCES
        .iter()
        .map(|(expected_id, raw)| {
            let mut asset: PetAsset = serde_json::from_str(raw)
                .unwrap_or_else(|e| panic!("invalid pet asset json for '{}': {}", expected_id, e));
            assert_eq!(
                asset.id, *expected_id,
                "pet asset id '{}' does not match manifest entry '{}'",
                asset.id, expected_id
            );
            asset.compiled = asset.shapes.iter().filter_map(compile_shape).collect();
            asset
        })
        .collect()
}

pub fn all_pets() -> &'static [PetAsset] {
    PET_REGISTRY.get_or_init(load_registry).as_slice()
}

pub fn default_pet_id() -> &'static str {
    let pets = all_pets();
    if pets.iter().any(|p| p.id == generated::DEFAULT_PET_ID) {
        generated::DEFAULT_PET_ID
    } else {
        pets.first().map(|p| p.id.as_str()).unwrap_or("ox")
    }
}

pub fn find_pet(id: &str) -> Option<&'static PetAsset> {
    all_pets().iter().find(|p| p.id == id)
}

pub fn is_valid_pet(id: &str) -> bool {
    find_pet(id).is_some()
}

pub fn pet_label(id: &str) -> &str {
    find_pet(id)
        .map(|p| p.name.as_str())
        .unwrap_or_else(|| find_pet(default_pet_id()).map(|p| p.name.as_str()).unwrap_or("桌宠"))
}

fn resolve_color(token: Option<&str>) -> Option<u8> {
    let raw = token?.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("none") {
        return None;
    }
    match raw.to_ascii_lowercase().as_str() {
        "paper" | "#fff" | "#ffffff" => Some(PAPER),
        "surface" | "#f2f2f2" => Some(SURFACE),
        "surface_key" | "#dadada" => Some(SURFACE_KEY),
        "ink" | "#000" | "#000000" => Some(INK),
        "ink_sub" => Some(INK_SUB),
        "ink_muted" => Some(INK_MUTED),
        hex if hex.starts_with('#') && hex.len() == 7 => {
            let r = u8::from_str_radix(&hex[1..3], 16).ok()?;
            let g = u8::from_str_radix(&hex[3..5], 16).ok()?;
            let b = u8::from_str_radix(&hex[5..7], 16).ok()?;
            let luma = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32).round();
            Some(luma.clamp(0.0, 255.0) as u8)
        }
        _ => None,
    }
}

fn should_draw(when: ShapeWhen, knock: bool) -> bool {
    match when {
        ShapeWhen::Always => true,
        ShapeWhen::Idle => !knock,
        ShapeWhen::Knock => knock,
    }
}

#[derive(Debug)]
enum PathToken {
    Cmd(char),
    Num(f32),
}

fn tokenize_svg_path(d: &str) -> Vec<PathToken> {
    let mut tokens = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() || ch == ',' {
            i += 1;
            continue;
        }
        if ch.is_ascii_alphabetic() {
            tokens.push(PathToken::Cmd(ch));
            i += 1;
            continue;
        }
        let start = i;
        if ch == '+' || ch == '-' {
            i += 1;
        }
        let mut seen_dot = false;
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c.is_ascii_digit() {
                i += 1;
            } else if c == '.' && !seen_dot {
                seen_dot = true;
                i += 1;
            } else {
                break;
            }
        }
        if i > start {
            if let Ok(v) = d[start..i].parse::<f32>() {
                tokens.push(PathToken::Num(v));
            }
        } else {
            i += 1;
        }
    }
    tokens
}

fn build_svg_path(d: &str, ox: f32, oy: f32) -> Option<tiny_skia::Path> {
    let tokens = tokenize_svg_path(d);
    let mut pb = PathBuilder::new();
    let mut idx = 0usize;
    let mut cmd = ' ';
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;

    let next_num = |tokens: &[PathToken], idx: &mut usize| -> Option<f32> {
        if let Some(PathToken::Num(v)) = tokens.get(*idx) {
            *idx += 1;
            Some(*v)
        } else {
            None
        }
    };

    while idx < tokens.len() {
        if let PathToken::Cmd(c) = tokens[idx] {
            cmd = c;
            idx += 1;
            if cmd == 'Z' || cmd == 'z' {
                pb.close();
                cx = sx;
                cy = sy;
                continue;
            }
        }

        match cmd {
            'M' | 'm' => {
                let Some(x) = next_num(&tokens, &mut idx) else { break };
                let Some(y) = next_num(&tokens, &mut idx) else { break };
                if cmd == 'm' {
                    cx += x;
                    cy += y;
                    cmd = 'l';
                } else {
                    cx = x;
                    cy = y;
                    cmd = 'L';
                }
                sx = cx;
                sy = cy;
                pb.move_to(ox + cx, oy + cy);
            }
            'L' | 'l' => {
                let Some(x) = next_num(&tokens, &mut idx) else { break };
                let Some(y) = next_num(&tokens, &mut idx) else { break };
                if cmd == 'l' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                pb.line_to(ox + cx, oy + cy);
            }
            'H' | 'h' => {
                let Some(x) = next_num(&tokens, &mut idx) else { break };
                cx = if cmd == 'h' { cx + x } else { x };
                pb.line_to(ox + cx, oy + cy);
            }
            'V' | 'v' => {
                let Some(y) = next_num(&tokens, &mut idx) else { break };
                cy = if cmd == 'v' { cy + y } else { y };
                pb.line_to(ox + cx, oy + cy);
            }
            'Q' | 'q' => {
                let Some(x1) = next_num(&tokens, &mut idx) else { break };
                let Some(y1) = next_num(&tokens, &mut idx) else { break };
                let Some(x) = next_num(&tokens, &mut idx) else { break };
                let Some(y) = next_num(&tokens, &mut idx) else { break };
                let (ax1, ay1, ax, ay) = if cmd == 'q' {
                    (cx + x1, cy + y1, cx + x, cy + y)
                } else {
                    (x1, y1, x, y)
                };
                pb.quad_to(ox + ax1, oy + ay1, ox + ax, oy + ay);
                cx = ax;
                cy = ay;
            }
            'C' | 'c' => {
                let Some(x1) = next_num(&tokens, &mut idx) else { break };
                let Some(y1) = next_num(&tokens, &mut idx) else { break };
                let Some(x2) = next_num(&tokens, &mut idx) else { break };
                let Some(y2) = next_num(&tokens, &mut idx) else { break };
                let Some(x) = next_num(&tokens, &mut idx) else { break };
                let Some(y) = next_num(&tokens, &mut idx) else { break };
                let (ax1, ay1, ax2, ay2, ax, ay) = if cmd == 'c' {
                    (cx + x1, cy + y1, cx + x2, cy + y2, cx + x, cy + y)
                } else {
                    (x1, y1, x2, y2, x, y)
                };
                pb.cubic_to(ox + ax1, oy + ay1, ox + ax2, oy + ay2, ox + ax, oy + ay);
                cx = ax;
                cy = ay;
            }
            'Z' | 'z' => {
                pb.close();
                cx = sx;
                cy = sy;
            }
            _ => {
                idx += 1;
            }
        }
    }

    pb.finish()
}

/// Renders the requested desktop pet centered at `(cx, cy)` and returns the
/// mallet hand anchor coordinates `(hand_x, hand_y)` in Pixmap space.
pub fn render_pet(pm: &mut Pixmap, pet_id: &str, cx: f32, cy: f32, knock: bool) -> (f32, f32) {
    let pet = find_pet(pet_id).or_else(|| find_pet(default_pet_id()));
    let Some(pet) = pet else {
        return (cx + 56.0, cy + 22.0);
    };

    let y = cy + if knock { pet.knock_bob } else { 0.0 };
    let xf = Transform::from_translate(cx, y);

    for shape in &pet.compiled {
        if !should_draw(shape.when, knock) {
            continue;
        }
        if let Some(fv) = shape.fill {
            pm.fill_path(&shape.path, &gray_paint(fv), FillRule::Winding, xf, None);
        }
        if let Some((sv, sw)) = shape.stroke {
            let st = Stroke {
                width: sw,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pm.stroke_path(&shape.path, &gray_paint(sv), &st, xf, None);
        }
    }

    (cx + pet.hand[0], y + pet.hand[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_pet_assets_load_and_render() {
        let pets = all_pets();
        assert!(pets.len() >= 3);
        assert!(find_pet("ox").is_some());
        assert!(find_pet("cat").is_some());
        assert!(find_pet("capybara").is_some());

        for pet in pets {
            let mut pm = Pixmap::new(320, 320).unwrap();
            let (hx_idle, hy_idle) = render_pet(&mut pm, &pet.id, 160.0, 160.0, false);
            assert!(hx_idle > 160.0 && hy_idle > 160.0);

            let (hx_knock, hy_knock) = render_pet(&mut pm, &pet.id, 160.0, 160.0, true);
            assert_eq!(hx_idle, hx_knock);
            assert!((hy_knock - hy_idle - pet.knock_bob).abs() < 0.01);

            // Ensure non-empty pixels were drawn
            assert!(pm.data().iter().any(|&b| b != 0));
        }
    }

    #[test]
    fn test_web_bundle_in_sync_with_manifest() {
        let js_path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/pets.js");
        let js = std::fs::read_to_string(js_path).expect("docs/pets.js should exist");
        for pet in all_pets() {
            assert!(
                js.contains(&format!("\"id\": \"{}\"", pet.id))
                    || js.contains(&format!("\"id\":\"{}\"", pet.id)),
                "docs/pets.js is missing pet '{}' — run python scripts/sync_pets.py",
                pet.id
            );
        }
    }
}
