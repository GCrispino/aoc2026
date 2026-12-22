use std::collections::{HashSet, VecDeque};

use regex::Regex;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Button {
    Append(u32),
    Divide(u32),
    Multiply(u32),
    Replace(u32, u32),
    ConvertOctal,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let chars: Vec<char> = value.chars().collect();

        if chars[0] != '[' || chars[chars.len() - 1] != ']' {
            return Err("".into());
        }

        let stripped = value
            .strip_prefix("[")
            .ok_or("error stripping prefix [")?
            .strip_suffix("]")
            .ok_or("error stripping suffix ]")?;

        let re_number_only = Regex::new(r"^[0-9]+$").map_err(|err| err.to_string())?;
        let re_multiply = Regex::new(r"^\*[0-9]+$").map_err(|err| err.to_string())?;
        let re_divide = Regex::new(r"^\/[0-9]+$").map_err(|err| err.to_string())?;
        let re_replace = Regex::new(r"^([0-9]+)->([0-9]+)$").map_err(|err| err.to_string())?;
        match stripped {
            "oct" => Ok(Button::ConvertOctal),
            "bksp" => Ok(Button::Backspace),
            s if re_number_only.is_match(stripped) => Ok(Button::Append(s.parse().expect(
                &format!("error parsing Button::Append: {} should be a number", s),
            ))),
            s if re_multiply.is_match(stripped) => {
                Ok(Button::Multiply(s[1..].parse().expect(&format!(
                    "error parsing Button::Multiply: {} should be a number",
                    &s[1..]
                ))))
            }
            s if re_divide.is_match(stripped) => Ok(Button::Divide(s[1..].parse().expect(
                &format!("error parsing Button::Divide: {} should be a number", s),
            ))),
            _ if re_replace.is_match(stripped) => {
                if let Some(captures) = re_replace.captures(stripped) {
                    let arg1: u32 = captures[1].parse().expect(&format!(
                        "error parsing arg1 of Button::Replace. {} should be a number",
                        &captures[1]
                    ));
                    let arg2: u32 = captures[2].parse().expect(&format!(
                        "error parsing arg2 of Button::Replace. {} should be a number",
                        &captures[2]
                    ));
                    return Ok(Button::Replace(arg1, arg2));
                }
                Err(format!("unrecognized button string '{}'", value))
            }
            _ => Err(format!("unrecognized button string '{}'", value)),
        }
    }
}

impl Button {
    pub fn apply(self: Self, input: u32) -> u32 {
        match self {
            Button::Append(arg) => {
                let arg_log10 = (arg as f32).log10() as u32;

                (input * u32::pow(10, arg_log10 + 1)) + arg
            }
            Button::Divide(arg) => input / arg,
            Button::Multiply(arg) => input * arg,
            Button::Replace(arg1, arg2) => {
                let input_str: String = input.to_string();

                let input_str_replaced = input_str.replace(&arg1.to_string(), &arg2.to_string());

                let res: u32 = input_str_replaced.parse().expect("should be a number");

                res
            }
            Button::ConvertOctal => {
                let converted_str = format!("{:o}", input);
                converted_str.parse().expect("error converting to octal")
            }
            Button::Backspace => {
                if input < 10 {
                    return 0;
                }

                input / 10
            }
        }
    }
}

pub fn apply_buttons(input: u32, buttons: &[Button]) -> u32 {
    let mut res = input;

    for btn in buttons {
        res = btn.apply(res);
    }

    res
}

type State = Vec<Button>;

fn n_digits(n: u32) -> u32 {
    if n == 0 {
        return 1;
    }
    let mut digits = 0;

    let mut n = n;
    while n > 0 {
        n = n / 10;
        digits += 1;
    }

    digits
}

pub fn search(buttons: &[Button], h: Option<u32>) -> HashSet<State> {
    let mut visited: HashSet<State> = HashSet::new();
    let mut n_visited: HashSet<u32> = HashSet::new();

    let mut to_visit: VecDeque<State> = VecDeque::from_iter(buttons.iter().map(|btn| vec![*btn]));

    while !to_visit.is_empty() {
        // println!("  to visit len: {}", to_visit.len());
        let btns = to_visit.pop_front().unwrap();

        let res = apply_buttons(0, &btns);
        if n_visited.contains(&res) {
            continue;
        }
        let digits = n_digits(res);
        if digits > 4 {
            // println!("  res = {}, n_digits(res): {}", res, digits);
            continue;
        }
        visited.insert(btns.clone());
        n_visited.insert(res);
        let n_btns = btns.len();

        if h == Some(n_btns as u32) {
            continue;
        }

        for btn in buttons {
            let mut new_btns = btns.clone();
            new_btns.push(btn.clone());

            if !visited.contains(&new_btns) {
                to_visit.push_back(new_btns);
            }
        }
    }

    visited
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append() {
        let input = 9;
        let btn = Button::Append(5);

        assert_eq!(95, btn.apply(input));
    }

    #[test]
    fn append_multiple_digits() {
        let input = 91;
        let btn = Button::Append(54);

        assert_eq!(9154, btn.apply(input));
    }

    #[test]
    fn divide() {
        let input = 9;
        let btn_two = Button::Divide(2);
        let btn_three = Button::Divide(3);

        assert_eq!(4, btn_two.apply(input));
        assert_eq!(3, btn_three.apply(input));
    }

    #[test]
    fn multiply() {
        let input = 9;
        let btn = Button::Multiply(3);

        assert_eq!(27, btn.apply(input));
    }

    #[test]
    fn replace() {
        let inputs: Vec<_> = vec![
            (101 as u32, (1 as u32, 8 as u32)),
            (101 as u32, (0 as u32, 8 as u32)),
        ]
        .iter()
        .map(|(input, (a, b))| (*input, Button::Replace(*a, *b)))
        .collect();

        let expected_outputs = vec![808, 181];
        let actual_outputs: Vec<_> = inputs
            .iter()
            .map(|(input, btn)| btn.apply(*input))
            .collect();

        assert_eq!(expected_outputs, actual_outputs);
    }

    #[test]
    fn convert_octal() {
        let input = 123;
        let btn = Button::ConvertOctal;
        let out = btn.apply(input);

        assert_eq!(173, out);
        assert_eq!(255, btn.apply(out));
    }

    #[test]
    fn backspace() {
        let input = 123;
        let btn = Button::Backspace;

        let out = btn.apply(input);

        assert_eq!(12, out);

        let out = btn.apply(out);
        assert_eq!(1, out);

        let out = btn.apply(out);
        assert_eq!(0, out);
    }

    #[test]
    fn should_apply_buttons() {
        let input = 0;

        let buttons_str = vec!["[9]", "[oct]", "[9]"];

        let btns_result: Result<Vec<Button>, String> = buttons_str
            .iter()
            .map(|btn_str| Button::try_from(*btn_str))
            .collect();

        let btns = btns_result.expect("should have parsed button string");

        assert_eq!(119, apply_buttons(input, &btns));
    }
}
