// Displace a shell along its unit normal by this distance in model units.
// layer runs from root (0) to tip (1). Mask out bare surfaces before drawing.
fn plush_pile_offset(layer: f32, mask: f32, length_units: f32) -> f32 {
    return saturate(layer) * saturate(mask) * max(0.0, length_units);
}

// Straight-alpha linear RGB for one shell over an opaque base, drawn root to tip.
// cell = rest position * tufts per model unit. Pass length(fwidth(cell)) in
// uniform fragment control flow, before any discard. Use the same shell count
// for every layer. Density controls total optical depth, independent of count.
fn plush_fleece(cell: vec3<f32>, footprint: f32, layer: f32, mask: f32,
                shells: u32, density: f32, linear_rgb: vec3<f32>) -> vec4<f32> {
    let t = saturate(layer);
    let detail = 1.0 - smoothstep(0.2, 0.8, footprint);
    var tuft = 0.0;
    if detail > 0.0 {
        tuft = (plush_vnoise(cell) - 0.5) * 2.0 * detail;
    }
    // Continuous undercoat, with gentle variation concentrated near the tips.
    let coverage = (1.0 - t * t) * (1.0 + 0.36 * tuft * t);
    let depth = max(density, 0.0) * saturate(mask) * coverage / f32(max(shells, 1u));
    let opacity = select(0.0, 1.0 - exp(-depth), shells > 0u);
    let tint = mix(0.87, 1.0, sqrt(t)) * (1.0 + 0.03 * tuft);
    return vec4<f32>(linear_rgb * tint, opacity);
}

// Rest-space fabric tint. A low pile value gives brushed fabric, high pile
// adds curled yarn. Supply a cell footprint computed before any discard.
fn plush_fabric_tint(cell: vec3<f32>, footprint: f32, pile: f32) -> f32 {
    let coarse = 1.0 - smoothstep(0.14, 0.52, footprint);
    if coarse <= 0.0 { return 1.0; }
    let nap = plush_vnoise(cell);
    let grain = plush_vnoise(cell * 2.15);
    let curl = sin(11.0 * nap + 4.0 * grain);
    let fine = 1.0 - smoothstep(0.14, 0.52, footprint * 2.15);
    return 1.0 + coarse * 0.24 * (nap - 0.5)
        + fine * (0.055 * saturate(pile) * curl + 0.20 * (grain - 0.5));
}

// Local fold domain for an ellipsoid or other SDF. x spans the panel,
// y runs from base to tip. The ridge is strongest along the centre.
fn plush_fold(q: vec3<f32>, width: f32, height: f32, depth: f32, bend: f32) -> vec3<f32> {
    let x = q.x / max(abs(width), 0.0001);
    let y = q.y / max(abs(height), 0.0001);
    let ridge = depth * exp(-x * x) * smoothstep(0.0, 0.38, y);
    let tip = bend * smoothstep(0.72, 1.0, y);
    return vec3<f32>(q.xy, q.z + ridge - tip);
}

// Expression channels are open, round, smile and squint, in that order.
// Head-local cheek and jaw offsets. Mirror the positive cheek centre, and
// leave the lip anchor stationary so a separate mouth pass stays registered.
fn plush_face_offset(h: vec3<f32>, cheek: vec3<f32>, radii: vec3<f32>,
                     lip: vec3<f32>, expression: vec4<f32>) -> vec3<f32> {
    let scale = max(abs(radii), vec3<f32>(0.0001));
    let q = (vec3<f32>(abs(h.x), h.yz) - cheek) / scale;
    let weight = exp(-dot(q, q)) * smoothstep(0.38, 0.81, abs(h.x) / max(abs(cheek.x), 0.0001));
    let jaw = smoothstep(0.21, 1.0, (lip.y - h.y) / scale.y)
        * smoothstep(-0.81, 0.48, (h.z - cheek.z) / scale.z);
    let lift = weight * (0.175 * expression.z + 0.10 * expression.w);
    let puff = weight * (0.057 * expression.z - 0.076 * expression.y);
    return vec3<f32>(0.0, scale.y * (lift - 0.267 * jaw * expression.x), scale.z * puff);
}
