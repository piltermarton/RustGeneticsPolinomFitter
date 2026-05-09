use plotters::prelude::*;
use rand::Rng;

struct Point {
    x: f64,
    y: f64,
}

struct Solution {
    anti_fittnes_value: Option<f64>,
    coafficients: Vec<f64>,
}
fn get_anti_fitness_score(coaffitiens: &Vec<f64>, points: &Vec<Point>) -> f64 {
    let mut error_sum = 0.0;
    for point in points.iter() {
        let calcValue = get_value_at(coaffitiens, point.x);
        error_sum += calculate_error_value(calcValue, point.y as f64);
    }
    return error_sum;
}
fn display_best_solution(
    points: &Vec<Point>,
    solution: &Solution,
    num_coafficients: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("plot.png", (800, 600)).into_drawing_area();
    // Background color
    root.fill(&WHITE)?;
    let xmin = -20f64;
    let xmax = 20f64;
    let ymin = -0f64;
    let ymax = 100f64;
    // Build chart
    let mut chart = ChartBuilder::on(&root)
        .caption(
            format!("Polinom fokszám: {}", num_coafficients),
            ("sans-serif", 30),
        )
        .margin(20)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(xmin..xmax, ymin..ymax)?;

    // Draw axes + grid
    chart.configure_mesh().draw()?;
    let line_points = get_points_to_draw_line(xmin, xmax, solution);
    let draw_points = points
        .iter()
        .map(|point| Circle::new((point.x, point.y), 5, RED.filled()));

    chart.draw_series(draw_points);
    chart.draw_series(LineSeries::new(line_points, &BLUE));

    Ok(())
}
fn get_points_to_draw_line(mut xmin: f64, xmax: f64, solution: &Solution) -> Vec<(f64, f64)> {
    let step_size = 0.01f64;
    let mut result: Vec<(f64, f64)> = Vec::new();
    while xmin <= xmax {
        let function_value = get_value_at(&solution.coafficients, xmin as f64);
        result.push((xmin, function_value));
        xmin += step_size;
    }

    return result;
}
fn calculate_error_value(calculated_value: f64, real_value: f64) -> f64 {
    return (calculated_value - real_value).powf(2.0);
}

fn get_value_at(coefficients: &Vec<f64>, x_value: f64) -> f64 {
    let mut result: f64 = 0.0;

    let len = coefficients.len();

    for i in 0..len {
        let power = (len - 1 - i) as f64;

        let term = x_value.powf(power) as f64 * coefficients[i];

        result += term;
    }

    return result;
}
fn mutate_solutions(a: &Solution, b: &Solution) -> Solution {
    if a.coafficients.len() != b.coafficients.len() {
        panic!("Vectros need to have the same length");
    }

    let mut new_coafficients: Vec<f64> = vec![];
    for i in 0..a.coafficients.len() {
        new_coafficients.push((a.coafficients[i] + b.coafficients[i]) / 2.0);
    }
    return Solution {
        anti_fittnes_value: None,
        coafficients: new_coafficients,
    };
}
fn init_random_solutions(count: u32, num_coafficients: u32) -> Vec<Solution> {
    let mut solutions: Vec<Solution> = Vec::new();
    let mut rng = rand::thread_rng();
    for _i in 0..count {
        let mut coafficients: Vec<f64> = vec![];
        for _j in 0..num_coafficients {
            let coaff = rng.gen_range(-30..30) as f64;
            coafficients.push(coaff);
        }
        solutions.push(Solution {
            anti_fittnes_value: None,
            coafficients: coafficients,
        });
    }
    return solutions;
}

fn set_anti_fittnes_values(solutions: &mut Vec<Solution>, points: &Vec<Point>) {
    for solution in solutions.iter_mut() {
        if solution.anti_fittnes_value.is_none() {
            solution.anti_fittnes_value =
                Some(get_anti_fitness_score(&solution.coafficients, points));
        }
    }
}
fn order_solutions(solutions: &mut Vec<Solution>) {
    solutions.sort_by(|a, b| {
        a.anti_fittnes_value
            .unwrap()
            .total_cmp(&b.anti_fittnes_value.unwrap())
    });
}
fn remove_bad_entities(solutions: &mut Vec<Solution>) {
    let keep_count = solutions.len() / 2;

    solutions.truncate(keep_count);
}

fn fill_the_gap_with_new_elements(old_solutions: &mut Vec<Solution>, full_count: u32) {
    let mut new_solutions: Vec<Solution> = Vec::new();
    let mut rng = rand::thread_rng();
    while (old_solutions.len() + new_solutions.len()) as u32 != full_count {
        let mother_index = rng.gen_range(0..old_solutions.len());
        let mut father_index = rng.gen_range(0..old_solutions.len());
        if mother_index == father_index {
            if father_index == 0 {
                father_index = 1;
            } else {
                father_index -= 1;
            }
        }
        let new_solution =
            mutate_solutions(&old_solutions[mother_index], &old_solutions[father_index]);
        new_solutions.push(new_solution);
    }
    old_solutions.append(&mut new_solutions);
}

fn main() {
    let test_points = vec![
        Point { x: 5.0, y: 13.0 }, 
        Point { x: 6.0, y: 22.0 },
        Point{x:0.0, y:40.0}];
    let num_coafficients = 4;
    let num_solutions = 100;
    let num_cycles = 2000;
    let mut solutions = init_random_solutions(num_solutions, num_coafficients);
    for _i in 0..num_cycles {
        set_anti_fittnes_values(&mut solutions, &test_points);
        order_solutions(&mut solutions);
        remove_bad_entities(&mut solutions);
        fill_the_gap_with_new_elements(&mut solutions, num_solutions);
    }

    set_anti_fittnes_values(&mut solutions, &test_points);
    let mut best_solution = &solutions[0];
    for solution in solutions.iter() {
        if solution.anti_fittnes_value < best_solution.anti_fittnes_value {
            best_solution = &solution;
        }
    }
    display_best_solution(&test_points, &best_solution, num_coafficients);
    let output = best_solution
        .coafficients
        .iter()
        .map(|x| {
            return x.to_string();
        })
        .collect::<Vec<String>>()
        .join(",");

    print!("{output}");
}
