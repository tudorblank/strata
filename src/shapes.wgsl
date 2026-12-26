// Everything Strata draws is one of these shapes, and each one covers a few pixels. See `Shape` in gpu.rs

struct Screen { size: vec2f, linear: u32, nothing: u32 }
@group(0) @binding(0) var<uniform> screen: Screen;
@group(0) @binding(1) var letters: texture_2d<f32>;

struct Shape {
    @location(0) a: vec4f,
    @location(1) b: vec4f,
    @location(2) clip: vec4f,
    @location(3) color: vec4f,
    @location(4) kind: u32,
    @location(5) more: vec2f,
}

struct Pixel {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) a: vec4f,
    @location(1) @interpolate(flat) b: vec4f,
    @location(2) @interpolate(flat) clip: vec4f,
    @location(3) @interpolate(flat) color: vec4f,
    @location(4) @interpolate(flat) kind: u32,
    @location(5) @interpolate(flat) more: vec2f,
}

const BOX = 0u;
const BORDER = 1u;
const LETTER = 2u;
const LINE = 3u;
const HEAD = 4u;
const SHADOW = 5u;
const GRID = 6u;

@vertex
fn corner(@builtin(vertex_index) number: u32, shape: Shape) -> Pixel {
    var low = shape.a.xy;
    var high = shape.a.xy + shape.a.zw;
    var room = 1.0;
    if shape.kind == LINE {
        low = min(shape.a.xy, shape.a.zw);
        high = max(shape.a.xy, shape.a.zw);
        room = shape.more.x * 0.5 + 1.0;
    } else if shape.kind == HEAD {
        low = min(min(shape.a.xy, shape.a.zw), shape.b.xy);
        high = max(max(shape.a.xy, shape.a.zw), shape.b.xy);
    } else if shape.kind == BORDER || shape.kind == SHADOW {
        room = shape.more.y + 1.0;
    } else if shape.kind == LETTER || shape.kind == GRID {
        room = 0.0;
    }
    // nothing outside its frame is worth a pixel
    low = max(low - room, shape.clip.xy);
    high = max(low, min(high + room, shape.clip.zw));
    let side = vec2f(f32(number & 1u), f32(number >> 1u));
    let at = mix(low, high, side);
    var out: Pixel;
    out.at = vec4f(at.x / screen.size.x * 2.0 - 1.0, 1.0 - at.y / screen.size.y * 2.0, 0.0, 1.0);
    out.a = shape.a;
    out.b = shape.b;
    out.clip = shape.clip;
    out.color = shape.color;
    out.kind = shape.kind;
    out.more = shape.more;
    return out;
}

// how far from the edge of a box with round corners. Inside is below zero
fn edge(at: vec2f, box: vec4f, round: f32) -> f32 {
    let half = box.zw * 0.5;
    let far = abs(at - box.xy - half) - half + round;
    return length(max(far, vec2f(0.0))) + min(max(far.x, far.y), 0.0) - round;
}

fn across(a: vec2f, b: vec2f) -> f32 { return a.x * b.y - a.y * b.x; }

// how far on the inner side of a line
fn inner(at: vec2f, from_: vec2f, to: vec2f, turn: f32) -> f32 {
    return across(to - from_, at - from_) * turn / max(distance(from_, to), 0.0001);
}

fn cover(in: Pixel) -> f32 {
    let at = in.at.xy;
    switch in.kind {
        case BOX: {
            if in.more.x <= 0.0 {
                let part = min(at + 0.5, in.a.xy + in.a.zw) - max(at - 0.5, in.a.xy);
                return clamp(part.x, 0.0, 1.0) * clamp(part.y, 0.0, 1.0);
            }
            return clamp(0.5 - edge(at, in.a, in.more.x), 0.0, 1.0);
        }
        case BORDER: {
            return clamp(in.more.y * 0.5 + 0.5 - abs(edge(at, in.a, in.more.x)), 0.0, min(in.more.y, 1.0));
        }
        case LETTER: {
            return textureLoad(letters, vec2i(floor(at - in.a.xy + in.b.xy)), 0).r;
        }
        case LINE: {
            // a curve is many short lines. Each one ends exactly where the next one starts, so no pixel counts twice
            if dot(at - in.a.xy, in.b.xy) < 0.0 || dot(at - in.a.zw, in.b.zw) >= 0.0 { return 0.0; }
            let far = abs(across(normalize(in.a.zw - in.a.xy), at - in.a.xy));
            return clamp(in.more.x * 0.5 + 0.5 - far, 0.0, min(in.more.x, 1.0));
        }
        case HEAD: {
            let turn = sign(across(in.a.zw - in.a.xy, in.b.xy - in.a.xy));
            let far = min(inner(at, in.a.xy, in.a.zw, turn), min(inner(at, in.a.zw, in.b.xy, turn), inner(at, in.b.xy, in.a.xy, turn)));
            return clamp(far + 0.5, 0.0, 1.0);
        }
        case SHADOW: {
            let far = clamp(0.5 - edge(at, in.a, in.more.x) / (in.more.y * 2.0), 0.0, 1.0);
            return far * far;
        }
        case GRID: {
            // the dots that are always there, and the ones halfway between them that come up while you zoom in
            let from_ = at - in.b.xy;
            let half = in.b.z * 0.5;
            let far = vec2f(distance(from_, round(from_ / in.b.z) * in.b.z), distance(from_, round(from_ / half) * half));
            let dots = clamp(in.more.x + 0.5 - far, vec2f(0.0), vec2f(1.0));
            return max(dots.x, dots.y * in.b.w);
        }
        default: { return 0.0; }
    }
}

@fragment
fn paint(in: Pixel) -> @location(0) vec4f {
    let part = cover(in);
    // mixed as plain numbers, like nearly every program does. A screen that wants light instead of numbers gets it translated
    var color = in.color.rgb;
    if screen.linear == 1u { color = select(pow((color + 0.055) / 1.055, vec3f(2.4)), color / 12.92, color <= vec3f(0.04045)); }
    return vec4f(color, in.color.a * part);
}
