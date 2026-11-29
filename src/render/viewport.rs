//! Aspect-correct viewport fitting and Liang–Barsky segment clipping.

pub type Point = (f64, f64);
pub type Segment = (Point, Point);

#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub x: [f64; 2],
    pub y: [f64; 2],
}

impl Viewport {
    pub fn new(points: &[Point], radius: f64, aspect: f64, zoom: f64, auto_fit: bool) -> Self {
        let aspect = aspect.max(0.1);
        let radius = radius.max(1e-6);
        let mut center = (0.0, 0.0);
        let (mut half_width, mut half_height) = (radius, radius);

        if auto_fit && points.len() >= 300 {
            let mut min = (f64::INFINITY, f64::INFINITY);
            let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
            for &(x, y) in points {
                min.0 = min.0.min(x);
                min.1 = min.1.min(y);
                max.0 = max.0.max(x);
                max.1 = max.1.max(y);
            }
            center = ((min.0 + max.0) * 0.5, (min.1 + max.1) * 0.5);
            half_width = ((max.0 - min.0) * 0.5).max(radius * 0.12);
            half_height = ((max.1 - min.1) * 0.5).max(radius * 0.12);
        }

        let height = half_height.max(half_width / aspect) * 1.14 / zoom.clamp(0.1, 10.0);
        let width = height * aspect;
        Self {
            x: [center.0 - width, center.0 + width],
            y: [center.1 - height, center.1 + height],
        }
    }

    pub fn width(self) -> f64 {
        self.x[1] - self.x[0]
    }

    pub fn height(self) -> f64 {
        self.y[1] - self.y[0]
    }

    pub fn contains(self, (x, y): Point) -> bool {
        (self.x[0]..=self.x[1]).contains(&x) && (self.y[0]..=self.y[1]).contains(&y)
    }

    pub fn clip(self, start: Point, end: Point) -> Option<Segment> {
        if self.contains(start) && self.contains(end) {
            return Some((start, end));
        }

        let dx = end.0 - start.0;
        let dy = end.1 - start.1;
        let mut enter: f64 = 0.0;
        let mut exit: f64 = 1.0;
        let boundaries = [
            (-dx, start.0 - self.x[0]),
            (dx, self.x[1] - start.0),
            (-dy, start.1 - self.y[0]),
            (dy, self.y[1] - start.1),
        ];

        for (p, q) in boundaries {
            if p == 0.0 {
                if q < 0.0 {
                    return None;
                }
                continue;
            }
            let t = q / p;
            if p < 0.0 {
                enter = enter.max(t);
            } else {
                exit = exit.min(t);
            }
            if enter > exit {
                return None;
            }
        }

        Some((
            (start.0 + enter * dx, start.1 + enter * dy),
            (start.0 + exit * dx, start.1 + exit * dy),
        ))
    }
}
