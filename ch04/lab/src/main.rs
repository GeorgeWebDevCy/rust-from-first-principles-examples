//! Lab 4: a calculator for whole numbers, with + - * / and the usual precedence.
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: calc <expression>, for example: calc \"2 + 3 * 4\"");
        process::exit(2);
    }
    let expression = args.join(" ");
    match evaluate(&expression) {
        Ok(value) => println!("{expression} = {value}"),
        Err(message) => {
            eprintln!("calc: {message}");
            process::exit(1);
        }
    }
}

/// Evaluates numbers and operators separated by spaces.
/// `*` and `/` bind more tightly than `+` and `-`; equal operators work left to right.
fn evaluate(expression: &str) -> Result<i64, String> {
    let tokens: Vec<&str> = expression.split_whitespace().collect();
    if tokens.is_empty() {
        return Err(String::from("the expression is empty"));
    }
    if tokens.len().is_multiple_of(2) {
        return Err(format!(
            "expected a number after {:?}",
            tokens[tokens.len() - 1]
        ));
    }

    let mut total = 0;
    let mut adding = true;
    let mut term = number(tokens[0])?;
    let mut i = 1;
    while i < tokens.len() {
        let operator = tokens[i];
        let right = number(tokens[i + 1])?;
        match operator {
            "*" => term = checked(term.checked_mul(right))?,
            "/" => {
                if right == 0 {
                    return Err(String::from("division by zero"));
                }
                term = checked(term.checked_div(right))?;
            }
            "+" | "-" => {
                total = add_term(total, term, adding)?;
                adding = operator == "+";
                term = right;
            }
            _ => return Err(format!("unknown operator {operator:?}")),
        }
        i += 2;
    }
    add_term(total, term, adding)
}

fn add_term(total: i64, term: i64, adding: bool) -> Result<i64, String> {
    if adding {
        checked(total.checked_add(term))
    } else {
        checked(total.checked_sub(term))
    }
}

fn number(token: &str) -> Result<i64, String> {
    match token.parse() {
        Ok(value) => Ok(value),
        Err(_) => Err(format!("expected a number, found {token:?}")),
    }
}

fn checked(result: Option<i64>) -> Result<i64, String> {
    match result {
        Some(value) => Ok(value),
        None => Err(String::from("the result is too large")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_number() {
        assert_eq!(evaluate("42"), Ok(42));
        assert_eq!(evaluate("-7"), Ok(-7));
    }

    #[test]
    fn precedence_and_left_to_right() {
        assert_eq!(evaluate("2 + 3 * 4"), Ok(14));
        assert_eq!(evaluate("2 * 3 + 4"), Ok(10));
        assert_eq!(evaluate("10 - 4 - 3"), Ok(3));
        assert_eq!(evaluate("100 / 10 / 5"), Ok(2));
        assert_eq!(evaluate("1 + 2 * 3 - 8 / 4"), Ok(5));
        assert_eq!(evaluate("7 / 2"), Ok(3));
    }

    #[test]
    fn errors() {
        assert_eq!(evaluate(""), Err(String::from("the expression is empty")));
        assert_eq!(evaluate("1 / 0"), Err(String::from("division by zero")));
        assert_eq!(
            evaluate("2 +"),
            Err(String::from("expected a number after \"+\""))
        );
        assert_eq!(
            evaluate("2 ^ 3"),
            Err(String::from("unknown operator \"^\""))
        );
        assert_eq!(
            evaluate("2 + two"),
            Err(String::from("expected a number, found \"two\""))
        );
        assert_eq!(
            evaluate("9223372036854775807 + 1"),
            Err(String::from("the result is too large"))
        );
    }
}
