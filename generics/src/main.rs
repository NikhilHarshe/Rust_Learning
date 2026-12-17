struct Point<T> {
    x: T,
    y: T,
}

#[derive(Debug)]
struct Point2<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point2<T, U>  {
    fn new(x: T, y:U) -> Self {
        Self {x, y}
    }

    fn mixup<X, Y>(self, point: Point2<X, Y>) -> Point2<T, Y> {
        Point2 { x: self.x, y: point.y }
    }
}


fn main() {
    // let list = vec![1, 2, 5, 6, 10, 4];
    // let list2 = vec![1.0, 2.3, 5.4, 6.0, 10.0, 4.6];

    // let largest = largets_i32(&list);
    // println!("The largest number is {largest}");

    // let largest2 = largets_i32(&list2);
    // println!("The largest number is {largest2}");

    // let point_a = Point { x: 10, y: 5 };
    let point_a = Point2 { x: 10, y: 5 };
    // let point_b = Point2 { x: 10, y: 8.9 };
    let point_b = Point2::new(10,  8.9);

    let point_c= point_a.mixup(point_b);

    println!("Point C = {point_c:?}");


}

// This is generic function which take any type
fn largets_i32<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    // std::cmp::PartialOrd is a traid
    let mut large_no = &list[0];

    for i in list {
        if i > large_no {
            large_no = i;
        }
    }

    large_no
}
