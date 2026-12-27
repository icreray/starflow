import package::ray::Ray;
import package::consts::{INF, TIE_EPS, PARALLEL_EPS};


struct Dda {
    cell: vec3i, // Current cell
    step: vec3i, // Direction to move in each axis
    t_max: vec3f, // Ray parameter at next x/y/z boundary
    t_delta: vec3f, // Distance in ray parameter between consecutive boundaries
    t: f32, // Current ray parameter
    normal: vec3i // Normal of entered face
}

// Initializes a half-open grid DDA. At an exact boundary, a negative ray
// belongs to the cell on the negative side; this avoids a one-cell error
// when entering a page/voxel from its high face.
fn dda_init(
    ray: Ray,
    grid_min: vec3f,
    cell_size: vec3f,
    entry_normal: vec3i
) -> Dda {
    let pos = ray.origin; // World-space pos
    let gpos = (pos - grid_min) / cell_size; // Grid-space pos

    // Get normalized direction for each axis
    let is_moving = abs(ray.direction) > vec3(PARALLEL_EPS);
    let step = vec3i(sign(ray.direction)) * vec3i(is_moving);

    // Handle near boundary coordinates
    let nearest = round(gpos);
    let eps = TIE_EPS * max(vec3f(1.0), abs(gpos));
    let is_on_boundary = abs(gpos - nearest) <= eps;

    let cell = select(
        vec3i(floor(gpos)),
        vec3i(nearest) + min(step, vec3i(0)),
        is_on_boundary
    );
    
    let next_boundary = vec3f(cell + max(step, vec3i(0)));

    let inv_dir = 1.0 / ray.direction;
        let t_max = select(
        vec3f(INF),
         (next_boundary - gpos) * cell_size * inv_dir,
        is_moving
    );

    let t_delta = select(
        vec3(INF),
        cell_size * abs(inv_dir),
        is_moving
    );

    return Dda(cell, step, t_max, t_delta, 0.0, entry_normal);
}


// Advances all axes that cross at the same time (within DDA_TIE_EPS).
// This avoids visiting edge/corner-only cells as zero-length segments.
fn dda_step(d: ptr<function, Dda>) {
    let t_next = min((*d).t_max.x, min((*d).t_max.y, (*d).t_max.z));
    let eps = TIE_EPS * max(1.0, abs(t_next));
    let is_crossed = (*d).t_max <= vec3<f32>(t_next + eps);

    let cell_delta = (*d).step * vec3i(is_crossed);
    
    (*d).cell += cell_delta;
    (*d).t_max += (*d).t_delta * vec3f(is_crossed);
    (*d).normal = -cell_delta;
    (*d).t = t_next;
}
