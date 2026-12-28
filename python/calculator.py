'''Калькулятор выражений на Python.

Возможности:
* арифметика: + - * / // % ^ ** ! и скобки;
* неявное умножение: 2(3 + 4), 2pi, 2sin(pi / 2);
* математические функции и константы;
* переменные (x = 5), ans и режимы углов deg / rad;
* интерактивный режим и вычисление выражения из командной строки.

Запуск:
    python calculator.py
    python calculator.py "2 + 2 * 2"
'''

from __future__ import annotations
import math
import re
import sys
from dataclasses import dataclass
from decimal import (Decimal, InvalidOperation, ROUND_HALF_UP, localcontext)
__version__ = '1.0.0'
Value = int | float

class CalcError(Exception):
    '''Ошибка вычисления выражения (с необязательной позицией в строке).'''

    def __init__(self, message: str, pos: int | None=None) -> None:
        super().__init__(message)
        self.message = message
        self.pos = pos


_OPERATOR_CHARS = '+-*/%^!'
_CHAR_REPLACEMENTS = {'×': '*', '÷': '/', '−': '-', '–': '-'}

@dataclass
class Token:
    kind: str
    value: object
    pos: int

def tokenize(text: str) -> list[Token]:
    '''Разбивает строку на токены. Бросает CalcError при недопустимом символе.'''

    tokens = []
    i, n = 0, len(text)
    while i < n:
        ch = text[i]
        if ch.isspace():
            i += 1
            continue
        if ch == 'π':
            tokens.append(Token('ident', 'pi', i))
            i += 1
            continue
        if ch in _CHAR_REPLACEMENTS:
            tokens.append(Token('op', _CHAR_REPLACEMENTS[ch], i))
            i += 1
            continue
        if ch.isdigit() or (ch == '.' and i + 1 < n and text[i + 1].isdigit()):
            start = i
            is_float = False
            while i < n and text[i].isdigit():
                i += 1
            if i < n and text[i] == '.':
                is_float = True
                i += 1
                while i < n and text[i].isdigit():
                    i += 1
            if i < n and text[i] in 'eE':
                j = i + 1
                if j < n and text[j] in '+-':
                    j += 1
                if j < n and text[j].isdigit():
                    is_float = True
                    i = j
                    while i < n and text[i].isdigit():
                        i += 1
            lexeme = text[start:i]
            if len(lexeme) > 4000:
                raise CalcError('слишком большое число', start)
            try:
                value = float(lexeme) if is_float else int(lexeme)
            except ValueError:
                raise CalcError(f'некорректное число «{lexeme}»', start) from None
            if is_float and math.isinf(value):
                raise CalcError('слишком большое число', start)
            tokens.append(Token('number', value, start))
            continue
        if ch.isalpha() or ch == '_':
            start = i
            while i < n and (text[i].isalnum() or text[i] == '_'):
                i += 1
            tokens.append(Token('ident', text[start:i].lower(), start))
            continue
        two = text[i:i + 2]
        if two in ('**', '//'):
            tokens.append(Token('op', two, i))
            i += 2
            continue
        if ch in _OPERATOR_CHARS:
            tokens.append(Token('op', ch, i))
            i += 1
            continue
        if ch in '(),':
            tokens.append(Token(ch, ch, i))
            i += 1
            continue
        raise CalcError(f'недопустимый символ «{ch}»', i)
    tokens.append(Token('end', None, n))
    return tokens

class Parser:
    def __init__(self, tokens: list[Token], calc: 'Calculator') -> None:
        self.tokens = tokens
        self.pos = 0
        self.calc = calc

    def peek(self) -> Token:
        return self.tokens[self.pos]

    def advance(self) -> Token:
        token = self.tokens[self.pos]
        self.pos += 1
        return token

    def is_op(self, *ops: str) -> bool:
        token = self.peek()
        return token.kind == 'op' and token.value in ops

    def parse(self) -> Value:
        if self.peek().kind == 'end':
            raise CalcError('пустое выражение')
        value = self.expr()
        token = self.peek()
        if token.kind != 'end':
            if token.kind == ')':
                raise CalcError('лишняя закрывающая скобка', token.pos)
            raise CalcError(f'неожиданный элемент «{token.value}»', token.pos)
        return value

    def expr(self) -> Value:
        value = self.term()
        while self.is_op('+', '-'):
            op = self.advance()
            rhs = self.term()
            value = self.calc.binary(op.value, value, rhs, op.pos)
        return value

    def term(self) -> Value:
        value = self.unary()
        while True:
            token = self.peek()
            if token.kind == 'op' and token.value in ('*', '/', '//', '%'):
                self.advance()
                rhs = self.unary()
                value = self.calc.binary(token.value, value, rhs, token.pos)
            elif token.kind in ('number', 'ident', '('):
                if token.kind == 'number':
                    raise CalcError('пропущен знак операции', token.pos)
                rhs = self.power()
                value = self.calc.binary('*', value, rhs, token.pos)
            else:
                break
        return value

    def unary(self) -> Value:
        if self.is_op('+', '-'):
            op = self.advance().value
            value = self.unary()
            if op == '-':
                return -value
            return +value
        return self.power()

    def power(self) -> Value:
        base = self.postfix()
        if self.is_op('^', '**'):
            token = self.advance()
            exponent = self.unary()
            return self.calc.binary('^', base, exponent, token.pos)
        return base

    def postfix(self) -> Value:
        value = self.primary()
        while self.is_op('!'):
            token = self.advance()
            value = self.calc.factorial(value, token.pos)
        return value

    def primary(self) -> Value:
        token = self.peek()
        if token.kind == 'number':
            self.advance()
            return token.value
        if token.kind == 'ident':
            self.advance()
            if self.peek().kind == '(':
                self.advance()
                args = []
                if self.peek().kind == ')':
                    self.advance()
                else:
                    while True:
                        args.append(self.expr())
                        if self.peek().kind == ',':
                            self.advance()
                        else:
                            break
                    if self.peek().kind == ')':
                        self.advance()
                    else:
                        raise CalcError('ожидалась запятая или закрывающая скобка', self.peek().pos)
                return self.calc.call(token.value, args, token.pos)
            return self.calc.lookup(token.value, token.pos)
        if token.kind == '(':
            self.advance()
            value = self.expr()
            if self.peek().kind != ')':
                raise CalcError('ожидалась закрывающая скобка', self.peek().pos)
            self.advance()
            return value
        if token.kind == 'end':
            raise CalcError('неожиданный конец выражения', token.pos)
        if token.kind == 'op':
            raise CalcError(f'неожиданный оператор «{token.value}»', token.pos)
        raise CalcError(f'неожиданный элемент «{token.value}»', token.pos)


class Calculator:
    '''Хранит переменные, режим углов и выполняет операции.'''

    MAX_FACTORIAL = 1000
    MAX_INT_POWER_DIGITS = 4000
    def __init__(self) -> None:
        self.angle_mode = 'rad'
        self.variables = {'ans': 0}
        self.constants = {'pi': math.pi, 'e': math.e, 'tau': math.tau}
        self.functions = self._build_functions()

    def evaluate(self, text: str) -> Value:
        '''Вычисляет выражение. Бросает CalcError при любой ошибке.'''

        tokens = tokenize(text)
        try:
            result = Parser(tokens, self).parse()
        except RecursionError:
            raise CalcError('выражение слишком сложное (слишком глубокая вложенность)') from None
        if isinstance(result, complex):
            raise CalcError('результат не является действительным числом')
        return result

    def lookup(self, name: str, pos: int | None=None) -> Value:
        if name in self.variables:
            return self.variables[name]
        if name in self.constants:
            return self.constants[name]
        if name in self.functions:
            raise CalcError(f'для функции {name}() нужны скобки, например {name}(0)', pos)
        raise CalcError(f'неизвестное имя «{name}»', pos)

    def call(self, name: str, args: list[Value], pos: int | None=None) -> Value:
        func = self.functions.get(name)
        if func is None:
            raise CalcError(f'неизвестная функция «{name}»', pos)
        try:
            result = func(*args)
        except CalcError as exc:
            if exc.pos is None:
                exc.pos = pos
            raise
        except TypeError:
            raise CalcError(f'неверное число аргументов для функции {name}()', pos) from None
        except ZeroDivisionError:
            raise CalcError('деление на ноль', pos) from None
        except ValueError:
            raise CalcError(f'{name}(): аргумент вне области определения', pos) from None
        except OverflowError:
            raise CalcError('слишком большое число', pos) from None
        if isinstance(result, complex):
            raise CalcError('результат не является действительным числом', pos)
        if isinstance(result, float) and not math.isfinite(result):
            raise CalcError('слишком большое число', pos)
        return result

    def binary(self, op: str, left: Value, right: Value, pos: int | None=None) -> Value:
        try:
            if op == '+':
                return self._finite(left + right, pos)
            if op == '-':
                return self._finite(left - right, pos)
            if op == '*':
                return self._finite(left * right, pos)
            if op == '/':
                if right == 0:
                    raise CalcError('деление на ноль')
                return self._finite(left / right, pos)
            if op == '//':
                if right == 0:
                    raise CalcError('деление на ноль')
                return self._finite(left // right, pos)
            if op == '%':
                if right == 0:
                    raise CalcError('деление на ноль')
                return self._finite(left % right, pos)
            if op == '^':
                return self._finite(self._power(left, right), pos)
        except CalcError as exc:
            if exc.pos is None:
                exc.pos = pos
            raise
        except OverflowError:
            raise CalcError('слишком большое число', pos) from None
        except ZeroDivisionError:
            raise CalcError('деление на ноль', pos) from None
        raise CalcError(f'неизвестная операция «{op}»', pos)

    def factorial(self, value: Value, pos: int | None=None) -> int:
        if isinstance(value, float):
            if not value.is_integer():
                raise CalcError('факториал определён только для целых неотрицательных чисел', pos)
            value = int(value)
        if value < 0:
            raise CalcError('факториал определён только для целых неотрицательных чисел', pos)
        if value > self.MAX_FACTORIAL:
            raise CalcError(f'слишком большое число для факториала (максимум {self.MAX_FACTORIAL})', pos)
        return math.factorial(value)

    @staticmethod
    def _finite(result: Value, pos: int | None=None) -> Value:
        '''Переполнение float (например, 1e308 * 10) превращает в понятную ошибку.'''

        if isinstance(result, float) and not math.isfinite(result):
            raise CalcError('слишком большое число', pos)
        return result

    def _power(self, base: Value, exponent: Value) -> Value:
        if isinstance(base, int) and isinstance(exponent, int) and exponent > 0 and abs(base) > 1 and exponent * math.log10(abs(base)) > self.MAX_INT_POWER_DIGITS:
            raise CalcError('слишком большое число')
        result = base ** exponent
        if isinstance(result, complex):
            raise CalcError('результат не является действительным числом (корень из отрицательного числа)')
        return result

    def _to_radians(self, x: Value) -> Value:
        if self.angle_mode == 'deg':
            return math.radians(x)
        return x

    def _from_radians(self, x: float) -> float:
        if self.angle_mode == 'deg':
            result = math.degrees(x)
            if abs(result) < 1e-12:
                return 0.0
            return float(f'{result:.12g}')
        return x

    def _build_functions(self) -> dict[str, object]:
        def clean(result: float) -> float:
            if abs(result) < 1e-12:
                return 0.0
            if self.angle_mode == 'deg':
                return float(f'{result:.12g}')
            return result

        def sin(x: Value) -> float:
            return clean(math.sin(self._to_radians(x)))

        def cos(x: Value) -> float:
            return clean(math.cos(self._to_radians(x)))

        def tan(x: Value) -> float:
            if self.angle_mode == 'deg' and abs((x - 90) % 180) < 1e-9:
                raise CalcError('тангенс не определён при этом угле')
            return clean(math.tan(self._to_radians(x)))

        def asin(x: Value) -> float:
            return self._from_radians(math.asin(x))

        def acos(x: Value) -> float:
            return self._from_radians(math.acos(x))

        def atan(x: Value) -> float:
            return self._from_radians(math.atan(x))

        def atan2(y: Value, x: Value) -> float:
            return self._from_radians(math.atan2(y, x))

        def cbrt(x: Value) -> float:
            if hasattr(math, 'cbrt'):
                return math.cbrt(x)
            return math.copysign(abs(x) ** 0.3333333333333333, x)

        def log(x: Value, base: Value=10.0) -> float:
            return math.log(x, base)

        def calc_round(x: Value, ndigits: Value=0) -> Value:
            if isinstance(ndigits, float) and ndigits.is_integer():
                ndigits = int(ndigits)
            if not isinstance(ndigits, int):
                raise CalcError('второй аргумент round() должен быть целым числом')
            if isinstance(x, int):
                if ndigits >= 0:
                    return x
                factor = 10 ** (-ndigits)
                q, r = divmod(abs(x), factor)
                if 2 * r >= factor:
                    q += 1
                result = q * factor
                if x >= 0:
                    return result
                return -result
            if ndigits > 15 or not math.isfinite(x):
                return x
            if ndigits < -308:
                return 0.0
            with localcontext() as ctx:
                ctx.prec = 60
                quantum = Decimal(1).scaleb(-ndigits)
                try:
                    return float(Decimal(str(x)).quantize(quantum, rounding=ROUND_HALF_UP))
                except InvalidOperation:
                    return x

        def sign(x: Value) -> int:
            return (x > 0) - (x < 0)

        def _min(*args: Value) -> Value:
            if not args:
                raise CalcError('min() требует хотя бы один аргумент')
            return min(args)

        def _max(*args: Value) -> Value:
            if not args:
                raise CalcError('max() требует хотя бы один аргумент')
            return max(args)

        return {'sin': sin, 'cos': cos, 'tan': tan, 'asin': asin, 'acos': acos, 'atan': atan, 'atan2': atan2, 'sinh': math.sinh, 'cosh': math.cosh, 'tanh': math.tanh, 'sqrt': math.sqrt, 'cbrt': cbrt, 'abs': abs, 'exp': math.exp, 'pow': self._power, 'hypot': math.hypot, 'ln': math.log, 'log': log, 'log2': math.log2, 'log10': math.log10, 'floor': math.floor, 'ceil': math.ceil, 'round': calc_round, 'min': _min, 'max': _max, 'sign': sign, 'fact': self.factorial, 'factorial': self.factorial, 'degrees': math.degrees, 'radians': math.radians}


_EXPONENT_RE = re.compile('e([+-])0*(\\d+)')

def _format_float(x: float) -> str:
    if math.isnan(x):
        return 'не число'
    if math.isinf(x):
        if x > 0:
            return 'бесконечность'
        return '-бесконечность'
    if x == 0:
        return '0'
    if x.is_integer() and abs(x) < 1e16:
        return str(int(x))
    text = f'{x:.12g}'
    def clean(match: re.Match[str]) -> str:
        sign = '-' if match.group(1) == '-' else ''
        return f'e{sign}{int(match.group(2))}'

    return _EXPONENT_RE.sub(clean, text)

def _format_big_int(value: int) -> str:
    sign = '-' if value < 0 else ''
    with localcontext() as ctx:
        ctx.prec = 12
        text = f'{Decimal(abs(value)):.11E}'
    mantissa, _, exponent = text.partition('E')
    mantissa = mantissa.rstrip('0').rstrip('.')
    return f'{sign}{mantissa}e{int(exponent)}'

def format_result(value: Value) -> str:
    '''Красиво печатает число: 4.0 -> «4», 0.30000000000000004 -> «0.3».'''

    if isinstance(value, int):
        if value.bit_length() <= 100:
            return str(value)
        return _format_big_int(value)
    return _format_float(float(value))

ASSIGNMENT_RE = re.compile('^\\s*([^\\W\\d]\\w*)\\s*=\\s*(?!=)(.+)$', re.UNICODE)

def execute_line(line: str, calc: Calculator) -> Value:
    '''Выполняет одну строку: «x = выражение» или просто выражение.'''

    match = ASSIGNMENT_RE.match(line)
    if match is None:
        return calc.evaluate(line)
    name = match.group(1).lower()
    if name == 'ans' or name in calc.constants or name in calc.functions:
        raise CalcError(f'имя «{name}» зарезервировано', match.start(1))
    expression = match.group(2)
    try:
        value = calc.evaluate(expression)
    except CalcError as exc:
        if exc.pos is not None:
            exc.pos += match.start(2)
        raise
    calc.variables[name] = value
    return value

USAGE = 'Калькулятор выражений на Python\n\nИспользование:\n  python calculator.py [опции] [выражение ...]\n\nЕсли выражение указано, оно вычисляется, результат печатается, и программа\nзавершается. Без аргументов запускается интерактивный режим.\n\nОпции:\n  --deg          начать в режиме градусов (по умолчанию — радианы)\n  --rad          начать в режиме радиан\n  -h, --help     показать эту справку\n  -v, --version  показать версию\n\nПримеры:\n  python calculator.py "2 + 2 * 2"\n  python calculator.py "sqrt(16) + 2^10"\n  python calculator.py --deg "sin(30) + cos(60)"\n'
REPL_HELP = 'Справка:\n  Операторы:  +  -  *  /  // (целочисленное деление)  % (остаток)\n              ^ или ** (степень)  ! (факториал)  ( ... )\n  Неявное умножение: 2(3+4), 2pi, 2sin(pi/2), (1+2)(3+4)\n  Константы:  pi, e, tau\n  Функции:    sin, cos, tan, asin, acos, atan, atan2,\n              sinh, cosh, tanh, sqrt, cbrt, abs, exp,\n              ln, log(x[, основание]), log2, log10,\n              floor, ceil, round(x[, знаков]), min, max, pow(a, b),\n              hypot(a, b), fact(n) / factorial(n), degrees, radians, sign\n  Переменные: x = 5   (затем можно писать x * 2)\n  ans         последний результат\n  Команды:    help, vars, history, clear, deg, rad, exit\n'

def print_error(line: str, exc: CalcError) -> None:
    print(f'Ошибка: {exc.message}')
    if exc.pos is not None:
        if 0 <= exc.pos <= len(line):
            print(f'  {line}')
            print('  ' + ' ' * exc.pos + '^')

def _print_variables(calc: Calculator) -> None:
    for name, value in calc.variables.items():
        print(f'  {name} = {format_result(value)}')

def repl(calc: Calculator) -> None:
    history = []
    print(f'Калькулятор выражений (Python), версия {__version__}.')
    print('Введите выражение, например: 2 + 2 * 2. Справка — help, выход — exit.')
    mode = 'градусы (deg)' if calc.angle_mode == 'deg' else 'радианы (rad)'
    print(f'Режим углов: {mode}.')
    while True:
        try:
            line = input('>>> ')
        except EOFError:
            print()
            return
        except KeyboardInterrupt:
            print('\n(ввод отменён; для выхода введите exit или нажмите Ctrl+D)')
            continue
        line = line.strip()
        if not line:
            continue
        command = line.lower()
        if command in ('exit', 'quit', 'q', 'выход'):
            print('До свидания!')
            return
        if command in ('help', '?', 'помощь', 'справка'):
            print(REPL_HELP)
            continue
        if command in ('vars', 'переменные'):
            _print_variables(calc)
            continue
        if command in ('history', 'история'):
            if not history:
                print('История пуста.')
            for number, (expr, result) in enumerate(history, 1):
                print(f'  {number}: {expr} = {result}')
            continue
        if command in ('clear', 'сброс'):
            calc.variables = {'ans': 0}
            history.clear()
            print('Переменные и история очищены.')
            continue
        if command in ('deg', 'rad'):
            calc.angle_mode = command
            mode = 'градусы (deg)' if command == 'deg' else 'радианы (rad)'
            print(f'Режим углов: {mode}.')
            continue
        try:
            value = execute_line(line, calc)
        except CalcError as exc:
            print_error(line, exc)
            continue
        except KeyboardInterrupt:
            print('Вычисление прервано.')
            continue
        calc.variables['ans'] = value
        text = format_result(value)
        history.append((line, text))
        print(f'= {text}')

def main(argv: list[str] | None=None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    calc = Calculator()
    expression_parts = []
    options_done = False
    for arg in args:
        if not options_done and arg == '--':
            options_done = True
            continue
        if not options_done and arg in ('-h', '--help'):
            print(USAGE)
            return 0
        if not options_done and arg in ('-v', '--version'):
            print(f'calculator {__version__}')
            return 0
        if not options_done and arg == '--deg':
            calc.angle_mode = 'deg'
            continue
        if not options_done and arg == '--rad':
            calc.angle_mode = 'rad'
            continue
        expression_parts.append(arg)
    if expression_parts:
        expression = ' '.join(expression_parts)
        try:
            value = calc.evaluate(expression)
        except CalcError as exc:
            print_error(expression, exc)
            return 1
        print(format_result(value))
        return 0
    repl(calc)
    return 0

if __name__ == '__main__':
    sys.exit(main())
