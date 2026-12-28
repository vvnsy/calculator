//! Интеграционные тесты вычислительного движка `calculator_rust::calc`.
//!
//! Запуск: `cargo test` (из папки `rust/`).

use calculator_rust::calc::{format_result, AngleMode, Calculator, Value};

fn eval_mode(expr: &str, mode: AngleMode) -> String {
    let mut calc = Calculator::new();
    calc.angle_mode = mode;
    let value = calc
        .evaluate(expr)
        .unwrap_or_else(|err| panic!("{expr:?}: {err}"));
    format_result(&value)
}

fn eval(expr: &str) -> String {
    eval_mode(expr, AngleMode::Rad)
}

fn eval_deg(expr: &str) -> String {
    eval_mode(expr, AngleMode::Deg)
}

fn error_mode(expr: &str, mode: AngleMode) -> String {
    let mut calc = Calculator::new();
    calc.angle_mode = mode;
    match calc.evaluate(expr) {
        Ok(value) => panic!("{expr:?}: ожидалась ошибка, получено {}", format_result(&value)),
        Err(err) => err,
    }
}

fn error(expr: &str) -> String {
    error_mode(expr, AngleMode::Rad)
}

fn assert_error(expr: &str, fragment: &str) {
    let err = error(expr);
    assert!(err.contains(fragment), "{expr:?}: {err:?} не содержит {fragment:?}");
}

#[test]
fn precedence() {
    assert_eq!(eval("2 + 2 * 2"), "6");
    assert_eq!(eval("2 + (2 * 2)"), "6");
    assert_eq!(eval("(2 + 2) * 2"), "8");
    assert_eq!(eval("2 + (3 * (4 - 1)) / 2"), "6.5");
}

#[test]
fn add_sub_mul() {
    assert_eq!(eval("10 - 3 - 2"), "5");
    assert_eq!(eval("10 / 2 / 5"), "1");
    assert_eq!(eval("2 * 3 + 4 * 5"), "26");
    assert_eq!(eval("10 - - - 5"), "5");
    assert_eq!(eval("2*-3"), "-6");
}

#[test]
fn division_floor_modulo() {
    assert_eq!(eval("7 / 2"), "3.5");
    assert_eq!(eval("10 / 4"), "2.5");
    assert_eq!(eval("7 // 2"), "3");
    assert_eq!(eval("-7 // 2"), "-4");
    assert_eq!(eval("7 % 3"), "1");
    assert_eq!(eval("-7 % 3"), "2");
    assert_eq!(eval("7.5 // 2"), "3");
    assert_eq!(eval("7.5 % 2"), "1.5");
}

#[test]
fn power() {
    assert_eq!(eval("2^10"), "1024");
    assert_eq!(eval("2**10"), "1024");
    assert_eq!(eval("2^3^2"), "512"); // степень правоассоциативна
    assert_eq!(eval("-2^2"), "-4");
    assert_eq!(eval("(-2)^2"), "4");
    assert_eq!(eval("2^-1"), "0.5");
    assert_eq!(eval("2^0.5"), "1.41421356237");
    assert_eq!(eval("2^64"), "18446744073709551616");
}

#[test]
fn implicit_multiplication() {
    assert_eq!(eval("2(3+4)"), "14");
    assert_eq!(eval("3(4+5)"), "27");
    assert_eq!(eval("(1+2)(3+4)"), "21");
    assert_eq!(eval("2pi"), "6.28318530718");
    assert_eq!(eval("2sin(pi/2)"), "2");
}

#[test]
fn factorial() {
    assert_eq!(eval("5!"), "120");
    assert_eq!(eval("0!"), "1");
    assert_eq!(eval("3!!"), "720");
    assert_eq!(eval("(2+3)!"), "120");
    assert_eq!(eval("fact(5)"), "120");
    assert_eq!(eval("factorial(5)"), "120");
}

#[test]
fn unicode_operators() {
    assert_eq!(eval("2×3"), "6");
    assert_eq!(eval("10÷2"), "5");
    assert_eq!(eval("5−2"), "3");
    assert_eq!(eval("π"), "3.14159265359");
}

#[test]
fn basic_functions() {
    assert_eq!(eval("sqrt(16)"), "4");
    assert_eq!(eval("sqrt(2)"), "1.41421356237");
    assert_eq!(eval("cbrt(-27)"), "-3");
    assert_eq!(eval("abs(-5)"), "5");
    assert_eq!(eval("sign(-3)"), "-1");
    assert_eq!(eval("sign(0)"), "0");
    assert_eq!(eval("hypot(3, 4)"), "5");
    assert_eq!(eval("pow(2, 10)"), "1024");
}

#[test]
fn logarithms_and_exp() {
    assert_eq!(eval("log(100)"), "2");
    assert_eq!(eval("log(8, 2)"), "3");
    assert_eq!(eval("ln(e)"), "1");
    assert_eq!(eval("log2(8)"), "3");
    assert_eq!(eval("log10(1000)"), "3");
    assert_eq!(eval("exp(1)"), "2.71828182846");
}

#[test]
fn min_max_floor_ceil() {
    assert_eq!(eval("min(3, 1, 2)"), "1");
    assert_eq!(eval("max(3, 1, 2)"), "3");
    assert_eq!(eval("floor(2.7)"), "2");
    assert_eq!(eval("ceil(2.1)"), "3");
    assert_eq!(eval("floor(-2.1)"), "-3");
    assert_eq!(eval("ceil(-2.1)"), "-2");
}

#[test]
fn rounding() {
    assert_eq!(eval("round(2.5)"), "3");
    assert_eq!(eval("round(-2.5)"), "-3");
    assert_eq!(eval("round(2.675, 2)"), "2.68");
    assert_eq!(eval("round(1.2345, 2)"), "1.23");
    assert_eq!(eval("round(1234.5678, 2)"), "1234.57");
    assert_eq!(eval("round(1234, -2)"), "1200");
    assert_eq!(eval("round(1250, -2)"), "1300");
    assert_eq!(eval("round(1234.5678, -2)"), "1200");
}

#[test]
fn trig_radians() {
    assert_eq!(eval("sin(pi/6)"), "0.5");
    assert_eq!(eval("cos(pi/3)"), "0.5");
    assert_eq!(eval("tan(pi/4)"), "1");
    assert_eq!(eval("asin(0.5)"), "0.523598775598");
    assert_eq!(eval("acos(0.5)"), "1.0471975512");
    assert_eq!(eval("atan(1)"), "0.785398163397");
    assert_eq!(eval("atan2(1, 1)"), "0.785398163397");
    assert_eq!(eval("degrees(pi)"), "180");
    assert_eq!(eval("radians(180)"), "3.14159265359");
    assert_eq!(eval("sinh(1)"), "1.17520119364");
    assert_eq!(eval("cosh(1)"), "1.54308063482");
    assert_eq!(eval("tanh(1)"), "0.761594155956");
}

#[test]
fn trig_degrees() {
    assert_eq!(eval_deg("sin(30)"), "0.5");
    assert_eq!(eval_deg("cos(60)"), "0.5");
    assert_eq!(eval_deg("tan(45)"), "1");
    assert_eq!(eval_deg("asin(0.5)"), "30");
    assert_eq!(eval_deg("acos(0.5)"), "60");
    assert_eq!(eval_deg("atan(1)"), "45");
    assert_eq!(eval_deg("atan2(1, 1)"), "45");
}

#[test]
fn constants() {
    assert_eq!(eval("pi"), "3.14159265359");
    assert_eq!(eval("tau"), "6.28318530718");
    assert_eq!(eval("e"), "2.71828182846");
}

#[test]
fn float_formatting() {
    assert_eq!(eval("0.1 + 0.2"), "0.3");
    assert_eq!(eval("1 / 3"), "0.333333333333");
    assert_eq!(eval("2/3"), "0.666666666667");
    assert_eq!(eval("1.0"), "1");
    assert_eq!(eval("3.50"), "3.5");
    assert_eq!(eval("1e-5"), "1e-5");
    assert_eq!(eval("0.0000001"), "1e-7");
    assert_eq!(eval("1e16"), "1e16");
}

#[test]
fn big_integers() {
    assert_eq!(eval("10^15"), "1000000000000000");
    assert_eq!(eval("10^16"), "10000000000000000");
    assert_eq!(
        eval("123456789012345678901234567890 * 2"),
        "246913578024691357802469135780"
    );
    assert_eq!(eval("2^100"), "1.26765060023e30");
    assert_eq!(eval("1000!"), "4.02387260077e2567");
}

#[test]
fn value_kinds_match_python() {
    let mut calc = Calculator::new();
    assert!(matches!(calc.evaluate("7 / 2"), Ok(Value::Float(_))));
    assert!(matches!(calc.evaluate("7 // 2"), Ok(Value::Int(_))));
    assert!(matches!(calc.evaluate("sqrt(16)"), Ok(Value::Float(_))));
    assert!(matches!(calc.evaluate("5!"), Ok(Value::Int(_))));
    assert!(matches!(calc.evaluate("round(1234, -2)"), Ok(Value::Int(_))));
    assert!(matches!(calc.evaluate("round(2.5)"), Ok(Value::Float(_))));
}

#[test]
fn syntax_errors() {
    assert_error("", "пустое выражение");
    assert_error("   ", "пустое выражение");
    assert_error("1 +", "неожиданный конец выражения");
    assert_error("(1+2", "ожидалась закрывающая скобка");
    assert_error("1+2)", "лишняя закрывающая скобка");
    assert_error("@", "недопустимый символ");
    assert_error("2 3", "пропущен знак операции");
    assert_error("0.5.5", "пропущен знак операции");
    assert_error("..5", "недопустимый символ");
}

#[test]
fn division_by_zero() {
    assert_eq!(error("1/0"), "деление на ноль");
    assert_eq!(error("1//0"), "деление на ноль");
    assert_eq!(error("1%0"), "деление на ноль");
    assert_eq!(error("0^-1"), "деление на ноль");
}

#[test]
fn domain_errors() {
    assert_error("sqrt(-1)", "вне области определения");
    assert_error("ln(0)", "вне области определения");
    assert_error("ln(-1)", "вне области определения");
    assert_error("asin(2)", "вне области определения");
    assert_error("(-1)^0.5", "не является действительным числом");
    assert_error("1.5!", "только для целых неотрицательных");
    assert_error("fact(-1)", "только для целых неотрицательных");
}

#[test]
fn tan_undefined_in_degrees() {
    assert!(error_mode("tan(90)", AngleMode::Deg).contains("не определён"));
    assert!(error_mode("tan(270)", AngleMode::Deg).contains("не определён"));
}

#[test]
fn name_and_arity_errors() {
    assert_error("foo(1)", "неизвестная функция");
    assert_error("x", "неизвестное имя");
    assert_error("sin()", "неверное число аргументов");
    assert_error("sin(1, 2)", "неверное число аргументов");
    assert_error("sin", "нужны скобки");
    assert_error("min()", "хотя бы один аргумент");
    assert_error("max()", "хотя бы один аргумент");
    assert_error("round(1.5, 1.5)", "второй аргумент round()");
}

#[test]
fn overflow_protection() {
    assert_error("1e400", "слишком большое число");
    assert_error("10^100000", "слишком большое число");
    assert_error("fact(1001)", "максимум 1000");
}

#[test]
fn ans_variable() {
    let mut calc = Calculator::new();
    let value = calc.evaluate("2 + 2").unwrap();
    calc.ans = value;
    assert_eq!(format_result(&calc.evaluate("ans * 10").unwrap()), "40");
}

#[test]
fn format_special_values() {
    assert_eq!(format_result(&Value::Float(f64::NAN)), "не число");
    assert_eq!(format_result(&Value::Float(f64::INFINITY)), "бесконечность");
    assert_eq!(format_result(&Value::Float(f64::NEG_INFINITY)), "-бесконечность");
}
