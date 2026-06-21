// CALCULATION FUNCTIONS
use std::f32::consts::PI;
use std::ops::{Add, Sub, Mul};

pub fn angle_from_points(point1: (f32, f32), point2: (f32, f32)) -> f32 {
    let dx: f32 = point2.0 - point1.0;
    let dy: f32 = point2.1 - point1.1;
    let anglerads: f32 = dy.atan2(dx);
    let angledg: f32 = anglerads * (180.0 / PI);
    return angledg
}

pub fn distance_squared<T>(point1: (T, T), point2: (T, T)) -> T
where
    T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Copy
{
    let distance1 = point2.0 - point1.0;
    let distance2 = point2.1 - point1.1;
    return distance1 * distance1 + distance2 * distance2
}

pub fn circle_colision<T>(point1: (T, T), radius1: T, point2: (T, T), radius2: T) -> bool
where
T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + PartialOrd + Copy
{
        let distance1 = point2.0 - point1.0;
    let distance2 = point2.1 - point1.1;
    let distance_sqr = distance1 * distance1 + distance2 * distance2;
    let radii_sqr = radius1 * radius1 + radius2 * radius2;
    return distance_sqr <= radii_sqr
}
