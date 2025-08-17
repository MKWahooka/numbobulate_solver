mod numbobulate;
use numbobulate::*;

fn main() {
    let result = numbobulate([1, 2, 6, 9], 71);
    print_result(result);
}

fn print_result(result: (Vec<i32>, Vec<Operation>)) {
    let (combo, ops) = result;
    let mut output = "".to_string();
    for i in 0..ops.len() {
        output.push_str(&format!("{} {} ", combo[i], ops[i]));
    }
    output.push_str(&format!("{}", combo[combo.len() - 1]));
    println!("{}", output)
}
