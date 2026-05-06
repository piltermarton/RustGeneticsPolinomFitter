use rand::Rng;

struct Point {
    x: i32,
    y: i32,
}

struct Solution {
    anti_fittnes_value: f64,
    coafficients: Vec<f64>,
}
fn get_anti_fitness_score(coaffitiens: &Vec<i32>, points: &Vec<Point>) -> f64 {
    let mut error_sum = 0.0;
    for point in points.iter() {
        let calcValue = get_value_at(coaffitiens, point.x);
        error_sum += calculate_error_value(calcValue, point.y as f64);
    }
    return error_sum;
}

fn calculate_error_value(calculated_value: f64, real_value: f64) -> f64 {
    return (calculated_value - real_value).powf(2.0);
}

fn get_value_at(coefficients: &Vec<i32>, x_value: i32) -> f64 {
    let mut result: f64 = 0.0;

    let len = coefficients.len();

    for i in 0..len {
        let power = (len - 1 - i) as u32;

        let term = (x_value.pow(power) * coefficients[i]) as f64;

        result += term;
    }

    return result;
}
fn mutate_coafficients(a: &Vec<f64>, b: &Vec<f64>) -> Vec<f64> {
    if a.len() != b.len() {
        panic!("Vectros need to have the same length");
    }

    let mut new_coafficients: Vec<f64> = vec![];
    for i in 0..a.len() {
        new_coafficients.push((a[i] + b[i]) / 2.0);
    }
    return new_coafficients;
}
fn init_random_solutions(count: u32, num_coafficients: u32) -> Vec<Solution> {
    let solutions: Vec<Solution> = Vec::new();
    let mut rng = rand::thread_rng();
    for i in 0..count {
        let mut coafficients: Vec<f64> = vec![];
        for j in 0..num_coafficients {
            let coaff = rng.gen_range(1..10) as f64;
            coafficients.push(coaff);
        }
    }
    return solutions;
}
fn main() {
    let test_points = vec![Point { x: 5, y: 13 }, Point { x: 6, y: 22 }];
    let num_coafficients = 2;
    let num_solutions = 100;
}
