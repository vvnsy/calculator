# Calculator

Калькулятор выражений в двух независимых реализациях:

- **Rust** — нативное GUI-приложение для Windows (Win32 API, без внешних GUI-библиотек);
- **Python** — GUI на Tkinter плюс консольный калькулятор (REPL и вычисление выражения из аргументов).

Обе версии используют одинаковый синтаксис, правила вычислений, форматирование результата и сообщения об ошибках.

## Возможности

- Арифметика: `+`, `-`, `*`, `/`, `//`, `%`, `^` / `**`, `!`, скобки.
- Неявное умножение: `2(3 + 4)`, `2pi`, `2sin(pi / 2)`, `(1 + 2)(3 + 4)`.
- Длинная целочисленная арифметика (big integers).
- Константы: `pi`, `e`, `tau`; символы `π`, `×`, `÷`, `−`.
- Функции: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`,
  `sqrt`, `cbrt`, `abs`, `exp`, `pow`, `hypot`, `ln`, `log(x[, основание])`,
  `log2`, `log10`, `floor`, `ceil`, `round(x[, знаков])`, `min`, `max`, `sign`,
  `fact` / `factorial`, `degrees`, `radians`.
- Режимы углов `deg` / `rad`.
- В Python-версии: переменные (`x = 5`), `ans`, история и команды REPL (`help`, `vars`, `history`, `clear`, `deg`, `rad`, `exit`).
- Светлая и тёмная темы, выбор запоминается в `%APPDATA%\py-calculator\settings.json`.
- Понятные сообщения об ошибках (деление на ноль, выход из области определения, переполнение и т. д.).

## Скачать

Готовые сборки для Windows x64 лежат в разделе [Releases](https://github.com/vvnsy/calculator/releases):

- `Calculator-Rust.exe` — портативный нативный exe (около 0,6 МБ);
- `Calculator-Python.exe` — сборка PyInstaller one-file (около 13 МБ, стартует дольше).

## Структура

```text
.
├── .github/
│   └── workflows/
│       └── ci.yml               # CI: тесты и сборка обеих версий
├── python/
│   ├── calculator.py            # вычислительный движок и консольный режим
│   ├── gui.py                   # GUI на tkinter
│   ├── icon.ico                 # иконка окна и exe
│   ├── build.ps1                # сборка exe (PyInstaller)
│   ├── requirements.txt         # зависимости только для сборки
│   └── tests/
│       └── test_calculator.py   # модульные тесты (unittest)
├── rust/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── src/
│   │   ├── main.rs              # точка входа GUI
│   │   ├── lib.rs
│   │   ├── calc.rs              # вычислительный движок
│   │   └── gui.rs               # Win32 GUI
│   ├── examples/
│   │   └── calc_cli.rs          # консольная обёртка для сверки результатов
│   ├── assets/
│   │   └── icon.ico
│   ├── tools/
│   │   ├── embed_icon.py        # встраивание иконки в ресурсы PE
│   │   └── make_icon.py         # генерация icon.ico
│   ├── tests/
│   │   └── calc.rs              # интеграционные тесты (cargo test)
│   └── build.ps1                # cargo build + встраивание иконки
├── LICENSE
└── README.md
```

## Python

Требуется Python 3.10+ (проверено на 3.15), сторонних зависимостей для запуска нет.

```powershell
cd python

# GUI
python gui.py

# вычислить выражение и выйти
python calculator.py "2 + 2 * 2"
python calculator.py --deg "sin(30) + cos(60)"

# интерактивный режим
python calculator.py
```

Примеры выражений:

```text
2 + 2 * 2          -> 6
2^3^2              -> 512
2(3 + 4)           -> 14
sqrt(16) + 2^10    -> 1028
round(2.675, 2)    -> 2.68
```

Тесты:

```powershell
python -m unittest discover -s python/tests -v
```

Сборка exe (PyInstaller):

```powershell
python -m pip install -r requirements.txt
.\build.ps1
# результат: python\dist\Calculator Python.exe
```

## Rust

Требуется Rust (MSVC toolchain, Windows x64) и Python 3 для скрипта встраивания иконки.

```powershell
cd rust

cargo run --release        # запуск GUI
cargo test --locked        # тесты движка
.\build.ps1                # сборка + иконка -> rust\dist\Calculator Rust.exe
```

Без скрипта: `cargo build --release --locked` создаст `rust\target\release\calculator-rust.exe`
(иконка окна при этом уже встроена в код, а иконка файла в проводнике добавляется скриптом `tools/embed_icon.py`).

Консольная сверка с Python-версией:

```powershell
"2 + 2 * 2`nsqrt(16)`nround(2.675, 2)" | cargo run --release --example calc_cli
```

## Разработка

- Python-движок и Rust-движок покрыты одинаковым набором тестовых выражений;
  `rust/examples/calc_cli.exe` удобно использовать для побайтовой сверки вывода с `python/calculator.py`.
- Перед коммитом стоит прогнать тесты обеих версий и сборку:
  `python -m unittest discover -s python/tests -v`, `cargo test --locked` (из `rust/`).
- CI (`.github/workflows/ci.yml`, GitHub Actions, `windows-latest`) на каждый push и pull request
  прогоняет тесты Python и Rust и собирает оба exe; workflow можно запустить вручную через `workflow_dispatch`.

## Лицензия

[MIT](LICENSE)
