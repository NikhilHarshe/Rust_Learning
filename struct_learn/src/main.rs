#[derive(Debug)]
struct AreaCal {
    weight: u32,
    height: u32,
}

impl AreaCal {
    fn calculate_area(&self) -> u32 {
        self.weight * self.height
    }

    fn can_hold(&self, other:AreaCal) -> bool {
        self.weight > other.weight && self.height > other.height
    }
}

fn main() {
    let dimention: AreaCal = AreaCal {
        weight: 100,
        height: 200,
    };

    let dimention1: AreaCal = AreaCal { weight: 90, height: 100 };

    println!("The area of {:?} is {}, ", dimention, dimention.calculate_area());

    println!("Can reactange 1 holds rectange 2, {}", dimention1.can_hold(dimention));
}

