use geo::{BallTreePoint, Centroid, Coord, MapCoords, Polygon};

use crate::{
    BLOCK_AREA_STATES,
    chart::{self, BlockArea, BlockAreaPosition, BlockAreaTrait},
    math::{self, safe_div},
    states::block_area::{BlockAreaData, EaseType, Transform},
};

// 已完成今日……
const SAMPLE_FREQUENCY: f64 = 30.0;

/// Initialize the block areas from a chart
pub fn init_block_area(chart: &chart::Chart, world_rect: &math::Rect) {
    let Some(ref block_area_list) = chart.block_area_list else {
        return;
    };
    BLOCK_AREA_STATES.with_borrow_mut(|data_sink| {
        data_sink.clear();
        for block_area in block_area_list {
            let mut data = BlockAreaData::default();
            data.state.enable = true;
            data.appear_time = block_area.appear_time;
            data.enable_time = block_area.enable_time;
            data.disable_time = block_area.disable_time;
            data.disappear_time = block_area.disappear_time;
            data.is_subtract = block_area.is_subtract;
            let duration = block_area.disappear_time - block_area.appear_time;
            let sample_step = 1.0 / SAMPLE_FREQUENCY;
            let init_polygon = get_init_polygon(block_area, world_rect);
            let mut times = (0..=(duration * SAMPLE_FREQUENCY).ceil() as i32)
                .map(|sample_i| f64::from(sample_i).mul_add(sample_step, block_area.appear_time))
                .chain(block_area.move_events.iter().map(|it| it.time))
                .chain(block_area.scale_events.iter().map(|it| it.time))
                .chain(block_area.rotate_events.iter().map(|it| it.time))
                .collect::<Vec<_>>();
            times.sort_by(f64::total_cmp);
            times.dedup();
            for time in times {
                let polygon = transform(&init_polygon, block_area, time, world_rect);
                data.events.push((time, polygon));
            }
            data_sink.push(data);
        }
    });
}

fn get_init_polygon(block_area: &BlockArea, world_rect: &math::Rect) -> Polygon {
    // 接缝很难看，所以……补齐一下？
    const AMPLIFIER: f64 = 1.0;
    let top_right = &block_area.top_right_percentage;
    let bottom_left = &block_area.bottom_left_percentage;
    let scale_x =
        1.0 + AMPLIFIER / (top_right.x - bottom_left.x).abs().max(f64::EPSILON) / world_rect.width;
    let scale_y =
        1.0 + AMPLIFIER / (top_right.y - bottom_left.y).abs().max(f64::EPSILON) / world_rect.height;
    let exterior = vec![
        (
            top_right.x * world_rect.width,
            top_right.y * world_rect.height,
        ),
        (
            bottom_left.x * world_rect.width,
            top_right.y * world_rect.height,
        ),
        (
            bottom_left.x * world_rect.width,
            bottom_left.y * world_rect.height,
        ),
        (
            top_right.x * world_rect.width,
            bottom_left.y * world_rect.height,
        ),
        (
            top_right.x * world_rect.width,
            top_right.y * world_rect.height,
        ),
    ];
    let polygon = Polygon::new(exterior.into(), vec![]);
    let center = polygon.centroid().expect("should have center").coord();
    polygon.map_coords(|it| it.scale(&center, scale_x, scale_y))
}

fn transform(
    polygon: &Polygon,
    block_area: &BlockArea,
    time: f64,
    world_rect: &math::Rect,
) -> Polygon {
    let init_center = polygon.centroid().expect("should have center").coord();
    let half = Coord {
        x: world_rect.width / 2.0,
        y: world_rect.height / 2.0,
    };
    let init_world_center = init_center - half;
    let center = init_world_center;
    let (center, scale) = fold_events(
        center,
        &block_area.scale_events,
        time,
        BlockAreaPosition { x: 1.0, y: 1.0 },
        |e| e.scale.clone(),
        |a, b, t| ease_pos(&a.scale, &b.scale, a.ease_type_x, a.ease_type_y, t),
        |c, cur, target| {
            c.scale(
                &cur.anchor.to_coord(world_rect),
                safe_div(target.x, cur.scale.x),
                safe_div(target.y, cur.scale.y),
            )
        },
    );
    let (center, rotate) = fold_events(
        center,
        &block_area.rotate_events,
        time,
        0.0,
        |e| e.rotation,
        |a, b, t| ease_lerp(a.rotation, b.rotation, a.ease_type, t),
        |c, cur, &target| c.rotate(&cur.anchor.to_coord(world_rect), target - cur.rotation),
    );
    let move_delta = sample_events(
        &block_area.move_events,
        time,
        |e| e.end_position.clone(),
        |a, b, t| {
            ease_pos(
                &a.end_position,
                &b.end_position,
                a.ease_type_x,
                a.ease_type_y,
                t,
            )
        },
    )
    .map_or_else(Coord::zero, |pos| {
        pos.to_coord(world_rect) - init_world_center
    });
    let final_center = center + move_delta + half;
    let (sx, sy) = (scale.x.abs(), scale.y.abs());
    polygon
        .map_coords(|it| {
            (it - init_center)
                .scale(&Coord::zero(), sx, sy)
                .rotate(&Coord::zero(), rotate)
                + final_center
        })
        .map_coords(|it| Coord {
            x: it.x,
            y: world_rect.height - it.y,
        })
}

fn ease_lerp(start: f64, end: f64, ease_raw: u32, time: f64) -> f64 {
    let ease = EaseType::try_from(ease_raw).expect("illegal ease type");
    ease.ease(time).mul_add(end - start, start)
}

fn ease_pos(
    a: &BlockAreaPosition,
    b: &BlockAreaPosition,
    ease_x: u32,
    ease_y: u32,
    t: f64,
) -> BlockAreaPosition {
    BlockAreaPosition {
        x: ease_lerp(a.x, b.x, ease_x, t),
        y: ease_lerp(a.y, b.y, ease_y, t),
    }
}

fn duration_percent(start_t: f64, end_t: f64, time: f64) -> f64 {
    let dt = end_t - start_t;
    if dt == 0.0 {
        1.0
    } else {
        (time - start_t) / dt
    }
}

fn sample_events<E, V>(
    events: &[E],
    time: f64,
    extract_value: impl Fn(&E) -> V,
    interpolator: impl Fn(&E, &E, f64) -> V,
) -> Option<V>
where
    E: BlockAreaTrait,
{
    let idx = events.iter().rposition(|e| e.time() <= time)?;
    let cur = &events[idx];
    Some(events.get(idx + 1).map_or_else(
        || extract_value(cur),
        |next| interpolator(cur, next, duration_percent(cur.time(), next.time(), time)),
    ))
}

fn fold_events<E, V>(
    center: Coord,
    events: &[E],
    time: f64,
    default: V,
    value_of: impl Fn(&E) -> V,
    interpolator: impl Fn(&E, &E, f64) -> V,
    center_transform: impl Fn(Coord, &E, &V) -> Coord,
) -> (Coord, V)
where
    E: BlockAreaTrait,
{
    let mut center = center;
    let Some(idx) = events.iter().rposition(|e| e.time() <= time) else {
        return (center, default);
    };
    for pair in events.windows(2).take(idx) {
        center = center_transform(center, &pair[0], &value_of(&pair[1]));
    }
    let cur = &events[idx];
    let val = events.get(idx + 1).map_or_else(
        || value_of(cur),
        |next| {
            let v = interpolator(cur, next, duration_percent(cur.time(), next.time(), time));
            center = center_transform(center, cur, &v);
            v
        },
    );
    (center, val)
}
