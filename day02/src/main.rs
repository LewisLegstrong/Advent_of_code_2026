fn part1(waypoint: &str, program: &str) -> u32 {
    let mut steps = 0;
    let mut i = 0;

    for p in program.chars() {
        if p == waypoint.chars().nth(i).unwrap() {
            steps += 6;
        } else {
            while p != waypoint.chars().nth(i).unwrap() {
                steps += 1;
                i += 1;
                if i == waypoint.len() {
                    i = 0;
                }
            }
        }
    }
    steps
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("Arguments missing: call the program with <WAYPOINT_STRING> <PROGRAM_STRING>");
        return;
    } else if args.len() > 3 {
        return;
    }

    let waypoint = &args[1];
    let program = &args[2];

    println!("There were a total of {} steps", part1(waypoint, program));
}

// Second method is to create a table with satrt point - goal point = x steps
