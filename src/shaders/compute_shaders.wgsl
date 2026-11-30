const K_n: f32 = 100000.0;    // N/m
const K_np: f32 = 200000.0;   // wall contact uses the full grain mass, 2x keeps the margin
const K_s = 50000.0;          // true shear stiffness once you move to Cundall-Strack
const Beta = 0.000001;        // restitution e ~ 0.8, glass on glass
const Alpha = 0.0;
const MU = 0.3;               // dry glass on glass
const C = 0;
// I = (2/5) * M * R * R

struct Params {
    gravity: vec3<f32>,
    friction_coeff: f32,
    n_grains: u32,
    n_planes: u32,
    n_rects: u32,
    n_tris: u32,
    n_lines: u32,
    n_segments: u32,
    dt: f32,
    _padding:u32
}

struct Plane {
    position: vec3<f32>,
    normal: vec3<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;

// Max storage buffer binding min spec browser is 8, abysmally low
@group(0) @binding(1) var<storage, read_write> positions: array<vec3<f32>>;
@group(0) @binding(2) var<storage, read_write> velocities_in: array<vec3<f32>>; // technically should not be written but is part of the same rw buffer as the rest of the data
@group(0) @binding(3) var<storage, read_write> velocities_out: array<vec3<f32>>;
@group(0) @binding(4) var<storage, read_write> orientations: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read_write> angular_velocities_in: array<vec3<f32>>; // technically should not be written but is part of the same rw buffer as the rest of the data
@group(0) @binding(6) var<storage, read_write> angular_velocities_out: array<vec3<f32>>;
@group(0) @binding(7) var<storage, read_write> forces: array<vec3<f32>>;
@group(0) @binding(8) var<storage, read_write> moments: array<vec3<f32>>;

@group(0) @binding(9) var<storage, read> radii: array<f32>;
@group(0) @binding(10) var<storage, read> masses: array<f32>;

@group(0) @binding(11) var<storage, read> planes: array<Plane>;

@compute
@workgroup_size(64)
fn collision_resolution(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.n_grains) { return; }
    forces[gid.x] = vec3(0);
    moments[gid.x] = vec3(0);
    for (var i: u32 = 0; i < params.n_grains; i += 1) {
        if (i == gid.x) {continue;}

        let from_self_to_other = positions[i] - positions[gid.x];
        let distance_between = length(from_self_to_other);
        let unit_from_self_to_other = from_self_to_other / distance_between;
        let overlap = radii[gid.x] + radii[i] - distance_between;
        if (overlap > 0) {
            let dv = velocities_in[gid.x] - velocities_in[i];
            let normal_dv = dot(dv, unit_from_self_to_other) * unit_from_self_to_other;

            let force_inc = - K_n * overlap * unit_from_self_to_other;
            forces[gid.x] += force_inc - Beta * K_n * normal_dv;

            // Relative velocity of self to other 
            let rel_contact_vel = dv 
                                            + cross(angular_velocities_in[gid.x], unit_from_self_to_other * radii[gid.x])
                                            + cross(angular_velocities_in[i], unit_from_self_to_other * radii[i]); // Sum because using unit_from_self_to_other
            let tangent_rel_contact_vel = rel_contact_vel - dot(rel_contact_vel, unit_from_self_to_other) * unit_from_self_to_other;
            let tan_force = K_s * (-tangent_rel_contact_vel) * params.dt; // negative relative velocity since force opposes self to other relative velocity
            let tan_force_mag = length(tan_force);
            let max_tan_force = length(force_inc) * MU + C;

            if (tan_force_mag > max_tan_force) {
                moments[gid.x] += cross(unit_from_self_to_other * radii[gid.x],tan_force / tan_force_mag * max_tan_force);
                forces[gid.x] += tan_force / tan_force_mag * max_tan_force;
            } else {
                moments[gid.x] += cross(unit_from_self_to_other * radii[gid.x],tan_force - K_s * (-tangent_rel_contact_vel) * Beta);
                forces[gid.x] += tan_force - K_s * (-tangent_rel_contact_vel) * Beta;
            }
        };
    };
}

@compute
@workgroup_size(64)
fn kin_collision_resolution(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.n_grains) { return; }
    if (positions[gid.x].y > 0.01) {
        for (var i: u32 = 0; i < params.n_planes; i += 1) {
            let relative_position = positions[gid.x] - planes[i].position;
            let true_normal = normalize(planes[i].normal);
            let distance_to_plane = dot(relative_position, true_normal);
            let overlap = radii[gid.x] - distance_to_plane;
            if (overlap > 0) {
                let dv = velocities_in[gid.x];
                let normal_dv = dot(dv, true_normal) * true_normal;
                let tangent_dv = dv - normal_dv;

                let force_inc = K_np * overlap * true_normal;

                forces[gid.x] += force_inc - Beta * K_np * normal_dv;

                let rel_contact_vel = dv
                                                + cross(angular_velocities_in[gid.x], -true_normal * radii[gid.x]);
                let tangent_rel_contact_vel = rel_contact_vel - dot(rel_contact_vel, -true_normal) * (-true_normal);
                let tan_force = K_s * (-tangent_rel_contact_vel) * params.dt;
                let tan_force_mag = length(tan_force);
                let max_tan_force = length(force_inc) * MU + C;

                if (tan_force_mag > max_tan_force) {
                    moments[gid.x] += cross(-true_normal * radii[gid.x],tan_force / tan_force_mag * max_tan_force);
                    forces[gid.x] += tan_force / tan_force_mag * max_tan_force;
                } else {
                    moments[gid.x] += cross(-true_normal * radii[gid.x], tan_force - K_s * (-tangent_rel_contact_vel) * Beta);
                    forces[gid.x] += tan_force - K_s * (-tangent_rel_contact_vel) * Beta;
                }
            }
        }
    }
}

@compute
@workgroup_size(64)
fn physics_resolution(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.n_grains) { return; }

    velocities_out[gid.x] = (velocities_in[gid.x] * (1 - Alpha * params.dt / 2) + params.gravity * params.dt + forces[gid.x] * params.dt / masses[gid.x])/(1 + Alpha * params.dt / 2);
    angular_velocities_out[gid.x] = (angular_velocities_in[gid.x] * (1 - Alpha * params.dt / 2) + 5 * moments[gid.x] * params.dt / (2 * masses[gid.x] * radii[gid.x]))/(1 + Alpha * params.dt / 2);

    positions[gid.x] += velocities_out[gid.x] * params.dt;
    orientations[gid.x] = normalize(quat_mul(vec4(angular_velocities_out[gid.x] * (0.5 * params.dt), 0), orientations[gid.x]) + orientations[gid.x]);
}


fn quat_mul(a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {
    // (x,y,z,w), Hamilton product
    return vec4(
        a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz),
        a.w * b.w - dot(a.xyz, b.xyz)
    );
}


