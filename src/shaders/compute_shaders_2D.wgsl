const K_n: f32 = 10000.0;
const K_np: f32 = 100000.0;
const K_s = 10000.0;
const Beta = 0.001;
const MU = 0.1;
const C = 0.1;
// I = (1/2) * M * R * R      ← disk, not sphere

struct Params {
    gravity: vec2<f32>,
    friction_coeff: f32,
    n_grains: u32,
    n_planes: u32,
    n_rects: u32,
    n_tris: u32,
    n_lines: u32,
    n_segments: u32,
    dt: f32,
    _padding: u32,
}
// offsets: gravity 0, friction 8, n_grains 12, ... dt 32, pad 36 → size 40, align 8
// Update the Rust-side Params type to match.

struct Line {
    position: vec2<f32>,
    angle: f32,   // 16 bytes total, no padding needed
}

@group(0) @binding(0) var<uniform> params: Params;

@group(0) @binding(1) var<storage, read_write> positions: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read_write> velocities_in: array<vec2<f32>>;
@group(0) @binding(3) var<storage, read_write> velocities_out: array<vec2<f32>>;
@group(0) @binding(4) var<storage, read_write> orientations: array<f32>;        // angle θ
@group(0) @binding(5) var<storage, read_write> angular_velocities_in: array<f32>;  // scalar ω
@group(0) @binding(6) var<storage, read_write> angular_velocities_out: array<f32>;
@group(0) @binding(7) var<storage, read_write> forces: array<vec2<f32>>;
@group(0) @binding(8) var<storage, read_write> moments: array<f32>;             // scalar torque

@group(0) @binding(9) var<storage, read> radii: array<f32>;
@group(0) @binding(10) var<storage, read> masses: array<f32>;
@group(0) @binding(11) var<storage, read> lines: array<Line>;

// 2D cross helpers
fn cross2(a: vec2<f32>, b: vec2<f32>) -> f32 { return a.x * b.y - a.y * b.x; }  // scalar
fn omega_cross(w: f32, r: vec2<f32>) -> vec2<f32> { return w * vec2(-r.y, r.x); } // ω × r as vector

@compute
@workgroup_size(64)
fn collision_resolution(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.n_grains) { return; }
    forces[gid.x] = vec2(0);
    moments[gid.x] = 0.0;
    for (var i: u32 = 0; i < params.n_grains; i += 1) {
        if (i == gid.x) { continue; }

        let from_self_to_other = positions[i] - positions[gid.x];
        let distance_between = length(from_self_to_other);
        let unit_from_self_to_other = from_self_to_other / distance_between;
        let overlap = radii[gid.x] + radii[i] - distance_between;
        if (overlap > 0) {
            let dv = velocities_in[gid.x] - velocities_in[i];
            let normal_dv = dot(dv, unit_from_self_to_other) * unit_from_self_to_other;

            let force_inc = - K_n * overlap * unit_from_self_to_other;
            forces[gid.x] += force_inc - Beta * K_n * normal_dv;

            // relative surface velocity, self w.r.t. other ("sum because" convention survives)
            let rel_contact_vel = dv
                + omega_cross(angular_velocities_in[gid.x], unit_from_self_to_other * radii[gid.x])
                + omega_cross(angular_velocities_in[i],    unit_from_self_to_other * radii[i]);
            let tangent_rel_contact_vel = rel_contact_vel
                - dot(rel_contact_vel, unit_from_self_to_other) * unit_from_self_to_other;
            let tan_force = K_s * (-tangent_rel_contact_vel) * params.dt;
            let tan_force_mag = length(tan_force);
            let max_tan_force = length(force_inc) * MU + C;

            if (tan_force_mag > max_tan_force) {
                let f_t = tan_force / tan_force_mag * max_tan_force;
                // τ = r × F — arm first, the shape that avoids the 3D argument-order trap
                moments[gid.x] += cross2(unit_from_self_to_other * radii[gid.x], f_t);
                forces[gid.x] += f_t;
            } else {
                let f_t = tan_force - K_s * tangent_rel_contact_vel * Beta;
                moments[gid.x] += cross2(unit_from_self_to_other * radii[gid.x], f_t);
                forces[gid.x] += f_t;
            }
        };
    };
}

@compute
@workgroup_size(64)
fn kin_collision_resolution(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.n_grains) { return; }
    for (var i: u32 = 0; i < params.n_planes; i += 1) {
        let relative_position = positions[gid.x] - lines[i].position;
        let true_normal = rotate(vec2f(1, 0), lines[i].angle);
        let distance_to_plane = dot(relative_position, true_normal);
        let overlap = radii[gid.x] - distance_to_plane;
        if (overlap > 0) {
            let dv = velocities_in[gid.x];
            let normal_dv = dot(dv, true_normal) * true_normal;

            let force_inc = K_np * overlap * true_normal;
            forces[gid.x] += force_inc - Beta * K_np * normal_dv;

            let rel_contact_vel = dv + omega_cross(angular_velocities_in[gid.x], -true_normal * radii[gid.x]);
            let tangent_rel_contact_vel = rel_contact_vel
                - dot(rel_contact_vel, -true_normal) * (-true_normal);
            let tan_force = K_s * (-tangent_rel_contact_vel) * params.dt;
            let tan_force_mag = length(tan_force);
            let max_tan_force = length(force_inc) * MU + C;

            if (tan_force_mag > max_tan_force) {
                let f_t = tan_force / tan_force_mag * max_tan_force;
                moments[gid.x] += cross2(-true_normal * radii[gid.x], f_t);
                forces[gid.x] += f_t;
            } else {
                let f_t = tan_force - K_s * tangent_rel_contact_vel * Beta;
                moments[gid.x] += cross2(-true_normal * radii[gid.x], f_t);
                forces[gid.x] += f_t;
            }
        };
    };
}

@compute
@workgroup_size(64)
fn physics_resolution(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.n_grains) { return; }

    velocities_out[gid.x] += params.gravity * params.dt + forces[gid.x] * params.dt / masses[gid.x];
    // ω += τ/I·dt with I = ½mR²  →  factor 2, not 5/2
    angular_velocities_out[gid.x] += 2.0 * moments[gid.x] * params.dt / (masses[gid.x] * radii[gid.x] * radii[gid.x]);

    positions[gid.x] += velocities_out[gid.x] * params.dt;
    orientations[gid.x] += angular_velocities_out[gid.x] * params.dt;  // angle: plain add, no quaternion, no normalize
}

fn rotate(v: vec2<f32>, a: f32) -> vec2<f32> {
    return vec2f(v.x * cos(a) - v.y * sin(a), v.x * sin(a) + v.y * cos(a));
}
