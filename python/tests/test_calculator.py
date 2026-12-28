"""Модульные тесты вычислительного движка (calculator.py).

Запуск из корня репозитория:
    python -m unittest discover -s python/tests -v
"""

from __future__ import annotations

import contextlib
import io
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import calculator
from calculator import CalcError, Calculator, execute_line, format_result, main, tokenize


class CalculatorTestCase(unittest.TestCase):
    def eval(self, expression: str, mode: str = 'rad') -> str:
        calc = Calculator()
        calc.angle_mode = mode
        return format_result(calc.evaluate(expression))

    def works(self, expression: str, expected: str | float | int, mode: str = 'rad') -> None:
        if isinstance(expected, (int, float)) and not isinstance(expected, bool):
            expected = format_result(expected)
        self.assertEqual(self.eval(expression, mode), expected, expression)


class TestArithmetic(CalculatorTestCase):
    def test_precedence(self):
        self.works('2 + 2 * 2', '6')
        self.works('2 + (2 * 2)', '6')
        self.works('(2 + 2) * 2', '8')
        self.works('2 + (3 * (4 - 1)) / 2', '6.5')

    def test_add_sub_mul(self):
        self.works('10 - 3 - 2', '5')
        self.works('10 / 2 / 5', '1')
        self.works('2 * 3 + 4 * 5', '26')
        self.works('10 - - - 5', '5')
        self.works('2*-3', '-6')

    def test_division_floor_modulo(self):
        self.works('7 / 2', '3.5')
        self.works('10 / 4', '2.5')
        self.works('7 // 2', '3')
        self.works('-7 // 2', '-4')
        self.works('7 % 3', '1')
        self.works('-7 % 3', '2')
        self.works('7.5 // 2', '3')
        self.works('7.5 % 2', '1.5')

    def test_power(self):
        self.works('2^10', '1024')
        self.works('2**10', '1024')
        self.works('2^3^2', '512')  # степень правоассоциативна
        self.works('-2^2', '-4')
        self.works('(-2)^2', '4')
        self.works('2^-1', '0.5')
        self.works('2^0.5', '1.41421356237')
        self.works('2^64', '18446744073709551616')

    def test_implicit_multiplication(self):
        self.works('2(3+4)', '14')
        self.works('3(4+5)', '27')
        self.works('(1+2)(3+4)', '21')
        self.works('2pi', '6.28318530718')
        self.works('2sin(pi/2)', '2')
        self.works('2*-3', '-6')

    def test_factorial(self):
        self.works('5!', '120')
        self.works('0!', '1')
        self.works('3!!', '720')
        self.works('(2+3)!', '120')
        self.works('fact(5)', '120')
        self.works('factorial(5)', '120')

    def test_percent_and_unicode_operators(self):
        self.works('2×3', '6')
        self.works('10÷2', '5')
        self.works('5−2', '3')
        self.works('π', '3.14159265359')


class TestFunctions(CalculatorTestCase):
    def test_basic_functions(self):
        self.works('sqrt(16)', '4')
        self.works('sqrt(2)', '1.41421356237')
        self.works('cbrt(-27)', '-3')
        self.works('abs(-5)', '5')
        self.works('sign(-3)', '-1')
        self.works('sign(0)', '0')
        self.works('hypot(3, 4)', '5')
        self.works('pow(2, 10)', '1024')

    def test_logarithms_and_exp(self):
        self.works('log(100)', '2')
        self.works('log(8, 2)', '3')
        self.works('ln(e)', '1')
        self.works('log2(8)', '3')
        self.works('log10(1000)', '3')
        self.works('exp(1)', '2.71828182846')

    def test_min_max_rounding(self):
        self.works('min(3, 1, 2)', '1')
        self.works('max(3, 1, 2)', '3')
        self.works('floor(2.7)', '2')
        self.works('ceil(2.1)', '3')
        self.works('floor(-2.1)', '-3')
        self.works('ceil(-2.1)', '-2')

    def test_round(self):
        self.works('round(2.5)', '3')
        self.works('round(-2.5)', '-3')
        self.works('round(2.675, 2)', '2.68')
        self.works('round(1.2345, 2)', '1.23')
        self.works('round(1234.5678, 2)', '1234.57')
        self.works('round(1234, -2)', '1200')
        self.works('round(1250, -2)', '1300')
        self.works('round(1234.5678, -2)', '1200')

    def test_trig_radians(self):
        self.works('sin(pi/6)', '0.5')
        self.works('cos(pi/3)', '0.5')
        self.works('tan(pi/4)', '1')
        self.works('asin(0.5)', '0.523598775598')
        self.works('acos(0.5)', '1.0471975512')
        self.works('atan(1)', '0.785398163397')
        self.works('atan2(1, 1)', '0.785398163397')
        self.works('degrees(pi)', '180')
        self.works('radians(180)', '3.14159265359')
        self.works('sinh(1)', '1.17520119364')
        self.works('cosh(1)', '1.54308063482')
        self.works('tanh(1)', '0.761594155956')

    def test_trig_degrees(self):
        self.works('sin(30)', '0.5', 'deg')
        self.works('cos(60)', '0.5', 'deg')
        self.works('tan(45)', '1', 'deg')
        self.works('asin(0.5)', '30', 'deg')
        self.works('acos(0.5)', '60', 'deg')
        self.works('atan(1)', '45', 'deg')
        self.works('atan2(1, 1)', '45', 'deg')

    def test_constants(self):
        calc = Calculator()
        self.assertEqual(format_result(calc.evaluate('pi')), '3.14159265359')
        self.assertEqual(format_result(calc.evaluate('tau')), '6.28318530718')
        self.assertEqual(format_result(calc.evaluate('e')), '2.71828182846')


class TestFormatting(CalculatorTestCase):
    def test_float_formatting(self):
        self.works('0.1 + 0.2', '0.3')
        self.works('1 / 3', '0.333333333333')
        self.works('2/3', '0.666666666667')
        self.works('1.0', '1')
        self.works('3.50', '3.5')
        self.works('1e-5', '1e-5')
        self.works('0.0000001', '1e-7')
        self.works('1e16', '1e16')

    def test_big_integers(self):
        self.works('10^15', '1000000000000000')
        self.works('10^16', '10000000000000000')
        self.works('123456789012345678901234567890 * 2', '246913578024691357802469135780')
        self.works('2^100', '1.26765060023e30')
        self.works('1000!', '4.02387260077e2567')

    def test_special_values(self):
        self.assertEqual(format_result(float('nan')), 'не число')
        self.assertEqual(format_result(float('inf')), 'бесконечность')
        self.assertEqual(format_result(float('-inf')), '-бесконечность')
        self.assertEqual(format_result(-0.0), '0')
        self.assertEqual(format_result(0), '0')


class TestErrors(CalculatorTestCase):
    def assert_error(self, expression: str, fragment: str, mode: str = 'rad') -> CalcError:
        calc = Calculator()
        calc.angle_mode = mode
        with self.assertRaises(CalcError, msg=expression) as ctx:
            calc.evaluate(expression)
        self.assertIn(fragment, ctx.exception.message)
        return ctx.exception

    def test_syntax_errors(self):
        self.assert_error('', 'пустое выражение')
        self.assert_error('   ', 'пустое выражение')
        self.assert_error('1 +', 'неожиданный конец выражения')
        self.assert_error('(1+2', 'ожидалась закрывающая скобка')
        self.assert_error('1+2)', 'лишняя закрывающая скобка')
        self.assert_error('@', 'недопустимый символ')
        self.assert_error('2 3', 'пропущен знак операции')
        self.assert_error('0.5.5', 'пропущен знак операции')
        self.assert_error('..5', 'недопустимый символ')

    def test_error_position(self):
        exc = self.assert_error('10 + @', 'недопустимый символ')
        self.assertEqual(exc.pos, 5)
        exc = self.assert_error('2 3', 'пропущен знак операции')
        self.assertEqual(exc.pos, 2)

    def test_division_by_zero(self):
        self.assert_error('1/0', 'деление на ноль')
        self.assert_error('1//0', 'деление на ноль')
        self.assert_error('1%0', 'деление на ноль')
        self.assert_error('0^-1', 'деление на ноль')

    def test_domain_errors(self):
        self.assert_error('sqrt(-1)', 'вне области определения')
        self.assert_error('ln(0)', 'вне области определения')
        self.assert_error('ln(-1)', 'вне области определения')
        self.assert_error('asin(2)', 'вне области определения')
        self.assert_error('(-1)^0.5', 'не является действительным числом')
        self.assert_error('1.5!', 'только для целых неотрицательных')
        self.assert_error('fact(-1)', 'только для целых неотрицательных')

    def test_tan_undefined_in_degrees(self):
        self.assert_error('tan(90)', 'не определён', 'deg')
        self.assert_error('tan(270)', 'не определён', 'deg')

    def test_name_and_arity_errors(self):
        self.assert_error('foo(1)', 'неизвестная функция')
        self.assert_error('x', 'неизвестное имя')
        self.assert_error('sin()', 'неверное число аргументов')
        self.assert_error('sin(1, 2)', 'неверное число аргументов')
        self.assert_error('sin', 'нужны скобки')
        self.assert_error('min()', 'хотя бы один аргумент')
        self.assert_error('max()', 'хотя бы один аргумент')
        self.assert_error('round(1.5, 1.5)', 'второй аргумент round()')

    def test_overflow_protection(self):
        self.assert_error('1e400', 'слишком большое число')
        self.assert_error('10^100000', 'слишком большое число')
        self.assert_error('fact(1001)', 'максимум 1000')


class TestState(CalculatorTestCase):
    def test_variables_and_ans(self):
        calc = Calculator()
        self.assertEqual(format_result(execute_line('x = 5', calc)), '5')
        self.assertEqual(format_result(calc.evaluate('x * 2')), '10')
        value = execute_line('y = x + 3', calc)
        calc.variables['ans'] = value
        result = calc.evaluate('ans + 1')
        calc.variables['ans'] = result
        self.assertEqual(format_result(result), '9')
        self.assertEqual(calc.variables, {'ans': 9, 'x': 5, 'y': 8})

    def test_assignment_is_case_insensitive(self):
        calc = Calculator()
        execute_line('MyVar = 2', calc)
        self.assertEqual(format_result(calc.evaluate('myvar + MYVAR')), '4')

    def test_reserved_names(self):
        for line in ('ans = 5', 'pi = 3', 'sin = 1'):
            calc = Calculator()
            with self.assertRaises(CalcError, msg=line) as ctx:
                execute_line(line, calc)
            self.assertIn('зарезервировано', ctx.exception.message)

    def test_assignment_error_position_is_shifted(self):
        calc = Calculator()
        with self.assertRaises(CalcError) as ctx:
            execute_line('x = 1 / 0', calc)
        self.assertEqual(ctx.exception.pos, 6)

    def test_tokenizer(self):
        tokens = tokenize('2 + pi')
        self.assertEqual([(t.kind, t.value) for t in tokens],
                         [('number', 2), ('op', '+'), ('ident', 'pi'), ('end', None)])


class TestCli(unittest.TestCase):
    def run_main(self, *args: str) -> tuple[int, str]:
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            code = main(list(args))
        return code, buffer.getvalue()

    def test_expression_argument(self):
        code, out = self.run_main('2', '+', '2', '*', '2')
        self.assertEqual(code, 0)
        self.assertEqual(out.strip(), '6')

    def test_deg_flag(self):
        code, out = self.run_main('--deg', 'sin(30)')
        self.assertEqual(code, 0)
        self.assertEqual(out.strip(), '0.5')

    def test_error_exit_code(self):
        code, out = self.run_main('1/0')
        self.assertEqual(code, 1)
        self.assertIn('деление на ноль', out)

    def test_version_and_help(self):
        code, out = self.run_main('--version')
        self.assertEqual(code, 0)
        self.assertIn(calculator.__version__, out)
        code, out = self.run_main('--help')
        self.assertEqual(code, 0)
        self.assertIn('Использование', out)


if __name__ == '__main__':
    unittest.main()
