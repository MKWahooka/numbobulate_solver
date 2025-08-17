use std::fmt;

#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Add,
    Multiply,
    Subtract,
}

impl Operation {
    pub fn apply(&self, a: i32, b: i32) -> i32 {
        match self {
            Operation::Add => a + b,
            Operation::Multiply => a * b,
            Operation::Subtract => a - b,
        }
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Operation::Add => write!(f, "+"),
            Operation::Multiply => write!(f, "*"),
            Operation::Subtract => write!(f, "-"),
        }
    }
}

fn get_operation_permutations(combo_length: u8) -> Vec<Vec<Operation>> {
    let operations = [Operation::Add, Operation::Multiply, Operation::Subtract];
    let mut permutations: Vec<Vec<Operation>> = Vec::new();

    match combo_length {
        2 => {
            for z in 0..3 {
                permutations.push(vec![operations[z]]);
            }
        }
        3 => {
            for y in 0..3 {
                for z in 0..3 {
                    permutations.push(vec![operations[y], operations[z]]);
                }
            }
        }
        4 => {
            for x in 0..3 {
                for y in 0..3 {
                    for z in 0..3 {
                        permutations.push(vec![operations[x], operations[y], operations[z]]);
                    }
                }
            }
        }
        _ => return vec![],
    }

    permutations
}

fn make_combo(
    nums: [i32; 4],
    indexes: Vec<usize>,
    level_combos: Vec<Vec<i32>>,
    combos: &mut Vec<Vec<i32>>,
) {
    if indexes.len() == 1 {
        for combo in level_combos {
            let mut new_combo = combo.clone();
            new_combo.push(nums[indexes[0]]);
            combos.push(new_combo);
        }
        return;
    }

    if level_combos.len() == 0 {
        for i in 0..indexes.len() {
            let new_combo = vec![nums[indexes[i]]];
            combos.push(new_combo.clone());
            let mut output_combos = Vec::new();
            output_combos.push(new_combo);
            let mut new_indexes = indexes.clone();
            new_indexes.remove(i);
            make_combo(nums, new_indexes, output_combos.clone(), combos);
        }
    }

    for i in 0..indexes.len() {
        let mut output_combos = Vec::new();
        for combo in level_combos.clone() {
            let mut new_combo = combo.clone();
            new_combo.push(nums[indexes[i]]);
            combos.push(new_combo.clone());
            output_combos.push(new_combo);
            let mut new_indexes = indexes.clone();
            new_indexes.remove(i);
            make_combo(nums, new_indexes, output_combos.clone(), combos);
        }
    }
}

fn get_number_combinations(nums: [i32; 4]) -> Vec<Vec<i32>> {
    let mut combos = vec![];

    make_combo(nums, vec![0, 1, 2, 3], vec![], &mut combos);
    combos.retain(|a| a.len() > 1);
    combos
}

pub fn numbobulate(nums: [i32; 4], goal: i32) -> (Vec<i32>, Vec<Operation>) {
    let combos = get_number_combinations(nums);
    let operations_for_2 = get_operation_permutations(2);
    let operations_for_3 = get_operation_permutations(3);
    let operations_for_4 = get_operation_permutations(4);

    for combo in combos {
        match combo.len() {
            4 => {
                for op_perm in &operations_for_4 {
                    let mut result = op_perm[0].apply(combo[0], combo[1]);
                    let mut i = 2;
                    for op_i in 1..op_perm.len() {
                        result = op_perm[op_i].apply(result, combo[i]);
                        i += 1;
                    }
                    if result == goal {
                        return (combo, op_perm.clone());
                    }
                }
            }
            3 => {
                for op_perm in &operations_for_3 {
                    let mut result = op_perm[0].apply(combo[0], combo[1]);
                    let mut i = 2;
                    for op_i in 1..op_perm.len() {
                        result = op_perm[op_i].apply(result, combo[i]);
                        i += 1;
                    }
                    if result == goal {
                        return (combo, op_perm.clone());
                    }
                }
            }
            2 => {
                for op_perm in &operations_for_2 {
                    let result = op_perm[0].apply(combo[0], combo[1]);
                    if result == goal {
                        return (combo, op_perm.clone());
                    }
                }
            }
            _ => {
                return (vec![], vec![]);
            }
        }
    }
    return (vec![], vec![]);
}

pub fn result_to_string(result: (Vec<i32>, Vec<Operation>)) -> String {
    let (combo, ops) = result;

    if combo.len() == 0 {
        return "No solution found".to_string();
    }

    let mut output = "".to_string();
    for i in 0..ops.len() {
        output.push_str(&format!("{} {} ", combo[i], ops[i]));
    }
    output.push_str(&format!("{}", combo[combo.len() - 1]));
    output
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_get_permutations() {
        let permutations = get_operation_permutations(4);
        assert!(permutations.len() == 27);
        let permutations = get_operation_permutations(3);
        assert!(permutations.len() == 9);
        let permutations = get_operation_permutations(2);
        assert!(permutations.len() == 3);
        let permutations = get_operation_permutations(1);
        assert!(permutations.len() == 0);
    }

    #[test]
    fn should_apply_operations_correctly() {
        let add = Operation::Add;
        let multiply = Operation::Multiply;
        let subtract = Operation::Subtract;

        assert_eq!(10, add.apply(6, 4));
        assert_eq!(10, multiply.apply(2, 5));
        assert_eq!(10, subtract.apply(11, 1));
    }

    #[test]
    fn should_get_combinations() {
        let combos = get_number_combinations([1, 2, 3, 4]);
        assert_eq!(combos.len(), 60)
    }
}
