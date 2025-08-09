#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn distance(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

pub struct Triangle {
    pub a: Point,
    pub b: Point,
    pub c: Point,
}

impl Triangle {
    pub fn new(a: Point, b: Point, c: Point) -> Self {
        Triangle { a, b, c }
    }

    pub fn area(&self) -> f64 {
        0.5 * ((self.a.x * (self.b.y - self.c.y)) +
               (self.b.x * (self.c.y - self.a.y)) +
               (self.c.x * (self.a.y - self.b.y))).abs()
    }

    pub fn is_equilateral(&self, tolerance: f64) -> bool {
        let side1 = self.a.distance(&self.b);
        let side2 = self.b.distance(&self.c);
        let side3 = self.c.distance(&self.a);

        (side1 - side2).abs() < tolerance && (side2 - side3).abs() < tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle_creation() {
        let p1 = Point { x: 0.0, y: 0.0 };
        let p2 = Point { x: 1.0, y: 0.0 };
        let p3 = Point { x: 0.5, y: 0.866 };
        let triangle = Triangle::new(p1, p2, p3);

        assert_eq!(triangle.a, p1);
        assert_eq!(triangle.b, p2);
        assert_eq!(triangle.c, p3);
    }

    #[test]
    fn test_triangle_area() {
        let p1 = Point { x: 0.0, y: 0.0 };
        let p2 = Point { x: 1.0, y: 0.0 };
        let p3 = Point { x: 0.5, y: 0.8660254 };
        let triangle = Triangle::new(p1, p2, p3);

        let expected_area = 0.4330127;
        assert!((triangle.area() - expected_area).abs() < 1e-7);
    }

    #[test]
    fn test_is_equilateral_true() {
        let p1 = Point { x: 0.0, y: 0.0 };
        let p2 = Point { x: 1.0, y: 0.0 };
        let p3 = Point { x: 0.5, y: (3.0_f64).sqrt() / 2.0 };
        let triangle = Triangle::new(p1, p2, p3);
        assert!(triangle.is_equilateral(1e-9));
    }

    #[test]
    fn test_is_equilateral_false() {
        let p1 = Point { x: 0.0, y: 0.0 };
        let p2 = Point { x: 2.0, y: 0.0 };
        let p3 = Point { x: 0.5, y: (3.0_f64).sqrt() / 2.0 };
        let triangle = Triangle::new(p1, p2, p3);
        assert!(!triangle.is_equilateral(1e-9));
    }
}
