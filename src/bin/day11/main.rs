use aoc2026::sample_utils::StringConsumer;
use aoc2026::{sample_utils, utils};

pub fn get_details<'a>() -> utils::ExecDetails<'a, Val, i64> {
    return utils::ExecDetails {
        day: 11,
        samples: &[
            utils::Sample {
                data: include_bytes!("sample"),
                task1_expected: Some(3_545),
                task2_expected: Some(40)
            },
        ],
        input: include_bytes!("input"),
        task1_function: utils::Task::Ref(task1),
        task2_function: utils::Task::Ref(task2),
        task1_input_expected: 72_868_401,
        task2_input_expected: 164_736_385_483_806,
    };
}

#[allow(unused)]
fn main() {
    utils::exec(&get_details());
}

type Val = i64;

#[derive(Copy)]
#[derive(Clone)]
pub enum VariableSubstitute<T> {
    Value(T),
    Register,
    NegativeRegister,
}

impl <T: std::ops::Neg<Output = T>> VariableSubstitute<T> {
    fn resolve(self, register: T) -> T {
        match self {
            VariableSubstitute::Value(v) => v,
            VariableSubstitute::Register => register,
            VariableSubstitute::NegativeRegister => -register,
        }
    }

    fn unwrap_val(self) -> T {
        match self {
            VariableSubstitute::Value(v) => v,
            _ => panic!("Unwrapped val on register"),
        }
    }
}
enum ConditionalSign {
    GreaterThan,
    LessThan,
}
struct Conditional {
    rhs: Val,
    sign: ConditionalSign,
}

impl Conditional {
    fn exec(&self, register: Val) -> bool {
        match self.sign {
            ConditionalSign::GreaterThan => register > self.rhs,
            ConditionalSign::LessThan => register < self.rhs,
        }
    }
}

struct Equation {
    x: VariableSubstitute<Val>,
    y: VariableSubstitute<Val>,
    conditional: Option<Conditional>,
}

impl Equation {
    fn evaluate(&self, register: Val) -> Val {
        if let Some(conditional) = &self.conditional {
            if !conditional.exec(register) {
                return register;
            }
        };

        let x = self.x.resolve(register);
        let y = self.y.resolve(register);

        x + y
    }
}

fn parse_equations(input: &[u8]) -> Vec<Equation> {
    let mut consumer = sample_utils::StringConsumer::from_bytes(input);
    let mut equations: Vec<Equation> = Vec::with_capacity(256);

    let parse_val = |x: u8, consumer: &mut StringConsumer| {
        let scale = if x == b'-' { consumer.skip(1); -1 } else { 1 };
        let scalar = consumer.next_i64();
        scalar * scale
    };

    let parse_variable = |x: u8, consumer: &mut StringConsumer, sign: u8| {
        match x {
            b'a' => {
                consumer.skip("acc".len());
                if sign == b'-' { VariableSubstitute::NegativeRegister } else { VariableSubstitute::Register }
            },
            b'-' | b'0'..=b'9' => {
                VariableSubstitute::Value(parse_val(x, consumer))
            },
            _ => unreachable!("Bad character {}", x)
        }
    };

    while !consumer.is_end() {
        consumer.skip("acc = ".len());
        let x = parse_variable(consumer.peek(), &mut consumer, b'+');
        consumer.skip(" ".len());
        let sign = consumer.next();
        consumer.skip(" ".len());
        let y = parse_variable(consumer.peek(), &mut consumer, sign);

        if consumer.is_end() || consumer.next() == b'\n' {
            equations.push(Equation { x, y, conditional: None, });
            continue;
        }

        consumer.skip("if acc ".len());
        let cond_sign = if consumer.next() == b'>' { ConditionalSign::GreaterThan } else { ConditionalSign::LessThan };
        consumer.skip(" ".len());
        let cond_y = parse_val(consumer.peek(), &mut consumer);
        consumer.skip(1);

        equations.push(
            Equation {
                x,
                y,
                conditional: Some(Conditional {
                    rhs: cond_y,
                    sign: cond_sign,
                })
            }
        )
    }



    equations
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> Val
{
    let mut val = 2026;
    let equations = parse_equations(input);

    for equation in equations {
        val = equation.evaluate(val)
    }

    val
}

struct SortedMinMaxPairList {
    pairs: Vec<(Val, Val)>,
}

impl SortedMinMaxPairList {
    fn insert(&mut self, pair: (Val, Val)) {
        assert!(pair.0 <= pair.1, "Min/max backwards");
        let mut new_pair = pair;

        let mut idx = match self.pairs.binary_search_by_key(&new_pair.0, |&(min, _)| min) {
            Ok(_) => panic!("Overlap: identical start found"),
            Err(i) => i,
        };

        // Merge down if boundaries are neighbours
        if idx > 0 && self.pairs[idx - 1].1 == new_pair.0 - 1 {
            new_pair = (self.pairs[idx - 1].0, new_pair.1);
            self.pairs.remove(idx - 1);
            idx -= 1;
        }
        // Merge up if boundaries are neighbours
        if idx < self.pairs.len() && self.pairs[idx].0 == new_pair.1 + 1 {
            new_pair = (new_pair.0, self.pairs[idx].1);
            self.pairs.remove(idx);
        }

        self.pairs.insert(idx, new_pair);
    }

    fn insert_clipped(&mut self, pair: (Val, Val), region: (Val, Val)) {
        // Find the overlapping regions
        let clipped = (pair.0.max(region.0), pair.1.min(region.1));

        // If its still a valid min/max pair the regions do overlap
        // & therefore th
        if clipped.0 <= clipped.1 {
            self.insert(clipped);
        }
    }
}

/// Inverse of the (unconditional) equation body: given the output, return the input
fn reverse_eq(ans: Val, lhs: VariableSubstitute<Val>, rhs: VariableSubstitute<Val>) -> Val {
    match lhs {
        VariableSubstitute::Value(lhs_val) => {
            let new_ans = ans - lhs_val;
            match rhs {
                VariableSubstitute::Register => new_ans,
                VariableSubstitute::NegativeRegister => -new_ans,
                _ => panic!("2 values in equation, no register")
            }
        }
        VariableSubstitute::NegativeRegister => rhs.unwrap_val() - ans,
        VariableSubstitute::Register => ans - rhs.unwrap_val(),
    }
}

pub fn task2(input: &[u8]) -> i64 {
    let equations = parse_equations(input);

    let mut sorted_pair_list = SortedMinMaxPairList {
        pairs: Vec::from([(2026 as Val, 2026 as Val)]),
    };

    for equation in equations.iter().rev() {
        let cur_answers_pairs = std::mem::take(&mut sorted_pair_list.pairs);

        // Calculate the boundaries for when the conditional is true & false
        let regions = equation.conditional.as_ref().map(|Conditional { rhs, sign }| match sign {
            ConditionalSign::GreaterThan => ((rhs + 1, Val::MAX), (Val::MIN, *rhs)),
            ConditionalSign::LessThan => ((Val::MIN, rhs - 1), (*rhs, Val::MAX)),
        });

        for answer_pair in cur_answers_pairs {
            // Calculate inputs which produce these answers
            let a = reverse_eq(answer_pair.0, equation.x, equation.y);
            let b = reverse_eq(answer_pair.1, equation.x, equation.y);
            // Ensure the inputs are in the correct min/max order
            let input_vals = (a.min(b), a.max(b));

            match regions {
                Some((true_region, false_region)) => {
                    // When the conditional is false the value passes the previous answer
                    // just passes through normally, the overlap of the answers & the
                    // false region is where that occurs
                    sorted_pair_list.insert_clipped(answer_pair, false_region);
                    // When the conditionals are true we use the reverse calculation, so we
                    // check where the reverse-calculated values overlap with the true values
                    sorted_pair_list.insert_clipped(input_vals, true_region);
                }
                None => sorted_pair_list.insert(input_vals),
            }
        }
    }

    sorted_pair_list.pairs.into_iter().map(|(min, max)| max - min + 1).sum::<i64>()
}
