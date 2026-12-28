'''Графический калькулятор на tkinter со светлой и тёмной темами.

Запуск:
    python gui.py

Вычисления выполняет тот же движок, что и у консольной версии (calculator.py),
поэтому доступны все функции, переменные ans и т. д.

Особенности оформления:
    * скруглённые кнопки, нарисованные на Canvas (быстро перерисовываются);
    * светлая и тёмная темы, переключение кнопкой ☾/☀ или Ctrl+T;
    * выбранная тема запоминается между запусками;
    * экран с «карточкой» и автоматическим размером шрифта для длинных выражений.
'''

from __future__ import annotations
import json
import os
import sys
import tkinter as tk
import tkinter.font as tkfont
from pathlib import Path
from calculator import (CalcError, Calculator, format_result)
BUTTONS: list[list[tuple[str, str]]] = [[('C', 'C'), ('⌫', '⌫'), ('(', '('), (')', ')'), ('÷', '/')], [('7', '7'), ('8', '8'), ('9', '9'), ('√', 'sqrt('), ('×', '*')], [('4', '4'), ('5', '5'), ('6', '6'), ('x²', '^2'), ('−', '-')], [('1', '1'), ('2', '2'), ('3', '3'), ('π', 'π'), ('+', '+')], [('0', '0'), ('.', '.'), ('^', '^'), ('%', '%'), ('=', '=')]]
LABEL_TO_TOKEN = {label: action for row in BUTTONS for label, action in row}
PRETTY = {'*': '×', '/': '÷', '-': '−', 'sqrt(': '√(', '^2': '²'}
KEY_CHARS = set('0123456789.+-*/()^%,') | set('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_')
OPERATOR_TOKENS = {'%', '*', '+', '-', '/', '^', '^2'}
LIGHT: dict[str, str] = {'bg': '#e9eef5', 'panel': '#ffffff', 'border': '#d9e0ea', 'text': '#111827', 'muted': '#6b7280', 'error': '#d92d20', 'digit_bg': '#ffffff', 'digit_hover': '#f1f5fb', 'digit_press': '#e3eaf4', 'digit_fg': '#111827', 'op_bg': '#e6edf9', 'op_hover': '#d8e4f6', 'op_press': '#c9d8f0', 'op_fg': '#1d4ed8', 'clear_bg': '#fde8e6', 'clear_hover': '#fbd7d4', 'clear_press': '#f7c2be', 'clear_fg': '#c62828', 'accent_bg': '#2f6fed', 'accent_hover': '#3b7bf5', 'accent_press': '#2559c7', 'accent_fg': '#ffffff', 'pill_bg': '#ffffff', 'pill_hover': '#eef2f9', 'pill_press': '#e1e8f3', 'pill_fg': '#374151'}
DARK: dict[str, str] = {'bg': '#0f1319', 'panel': '#181e27', 'border': '#2a3240', 'text': '#f3f6fb', 'muted': '#8a94a6', 'error': '#ff6b6b', 'digit_bg': '#1f2733', 'digit_hover': '#28323f', 'digit_press': '#323e4e', 'digit_fg': '#f3f6fb', 'op_bg': '#1d2c44', 'op_hover': '#253a5a', 'op_press': '#2e4670', 'op_fg': '#9dc0ff', 'clear_bg': '#3a2226', 'clear_hover': '#4a2a2f', 'clear_press': '#5c3238', 'clear_fg': '#ff8a8a', 'accent_bg': '#3b82f6', 'accent_hover': '#4b8ff8', 'accent_press': '#2f6fe0', 'accent_fg': '#ffffff', 'pill_bg': '#1b222c', 'pill_hover': '#232c39', 'pill_press': '#2c3747', 'pill_fg': '#c6cfdd'}
THEMES: dict[str, dict[str, str]] = {'light': LIGHT, 'dark': DARK}
COLORS: dict[str, str] = dict(LIGHT)
_FONT_FAMILY: str | None = None

def _pick_family(root: tk.Misc) -> str:
    '''Выбирает первый доступный шрифт из списка (с кешированием).'''

    global _FONT_FAMILY
    if _FONT_FAMILY is not None:
        return _FONT_FAMILY
    try:
        available = set(tkfont.families(root))
    except tk.TclError:
        available = set()
    for name in ('Segoe UI', 'SF Pro Display', 'Inter', 'Ubuntu', 'Noto Sans', 'DejaVu Sans', 'Arial', 'Helvetica'):
        if name in available:
            _FONT_FAMILY = name
            break
    else:
        _FONT_FAMILY = 'Helvetica'
    return _FONT_FAMILY

def _settings_path() -> Path:
    '''Путь к файлу настроек (тема запоминается между запусками).'''

    base = os.environ.get('APPDATA')
    if not base:
        base = os.environ.get('XDG_CONFIG_HOME') or str(Path.home() / '.config')
    return Path(base) / 'py-calculator' / 'settings.json'

def _system_prefers_dark() -> bool:
    '''Смотрит на системную тему Windows (на других ОС — светлая по умолчанию).'''

    if sys.platform == 'win32':
        try:
            import winreg
            key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, 'Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize')
            try:
                value, _ = winreg.QueryValueEx(key, 'AppsUseLightTheme')
            finally:
                winreg.CloseKey(key)
            return value == 0
        except (OSError, ValueError):
            return False
    return False

def _load_theme() -> str:
    try:
        data = json.loads(_settings_path().read_text(encoding='utf-8'))
        name = data.get('theme')
        if name in THEMES:
            return name
    except (OSError, ValueError, AttributeError):
        pass
    if _system_prefers_dark():
        return 'dark'
    return 'light'

def _save_theme(name: str) -> None:
    try:
        path = _settings_path()
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({'theme': name}), encoding='utf-8')
    except OSError:
        pass

def _resource_path(name: str) -> Path:
    '''Путь к ресурсу: рядом со скриптом или внутри собранного exe.'''

    base = getattr(sys, '_MEIPASS', None)
    if base:
        return Path(base) / name
    return Path(__file__).resolve().parent / name

def _set_window_icon(root: tk.Tk) -> None:
    '''Ставит иконку окну (Windows), если рядом есть icon.ico.'''

    icon = _resource_path('icon.ico')
    if sys.platform != 'win32' or not icon.exists():
        return
    try:
        root.iconbitmap(default=str(icon))
    except tk.TclError:
        pass

class RoundButton(tk.Canvas):
    '''Кнопка со скруглёнными углами: рисуется на Canvas, поэтому выглядит
    одинаково на всех системах и перерисовывается только при наведении,
    нажатии, изменении размера или темы.'''

    def __init__(self, master: tk.Misc, text: str, command, *, kind: str='digit', font: tuple[str, int] | tuple[str, int, str]=('Segoe UI', 15), **kwargs) -> None:
        super().__init__(master, highlightthickness=0, bd=0, bg=COLORS['bg'], cursor='hand2', takefocus=0, **kwargs)
        self.text = text
        self.command = command
        self.kind = kind
        self.font = font
        self._hover = False
        self._pressed = False
        self._idle_redraw = None
        self.bind('<Configure>', self._schedule_redraw)
        self.bind('<Enter>', self._on_enter)
        self.bind('<Leave>', self._on_leave)
        self.bind('<ButtonPress-1>', self._on_press)
        self.bind('<ButtonRelease-1>', self._on_release)

    def invoke(self) -> None:
        '''Нажатие «как мышью» — используется в тестах и по Enter с клавиатуры.'''

        self.command()

    def set_text(self, text: str) -> None:
        if text != self.text:
            self.text = text
            self.redraw()

    def theme_changed(self) -> None:
        self.configure(bg=COLORS['bg'])
        self.redraw()

    def _resolve_fill(self) -> tuple[str, str]:
        prefix = self.kind
        if self._pressed:
            fill = COLORS[f'{prefix}_press']
        elif self._hover:
            fill = COLORS[f'{prefix}_hover']
        else:
            fill = COLORS[f'{prefix}_bg']
        return fill, COLORS[f'{prefix}_fg']

    def _round_rect(self, x1: float, y1: float, x2: float, y2: float, r: float, **kw):
        r = max(0.0, min(r, (x2 - x1) / 2, (y2 - y1) / 2))
        points = [x1 + r, y1, x2 - r, y1, x2, y1, x2, y1 + r, x2, y2 - r, x2, y2, x2 - r, y2, x1 + r, y2, x1, y2, x1, y2 - r, x1, y1 + r, x1, y1]
        return self.create_polygon(points, smooth=True, splinesteps=16, **kw)

    def redraw(self) -> None:
        width = self.winfo_width()
        height = self.winfo_height()
        if width <= 1 or height <= 1:
            return None
        self.delete('all')
        fill, fg = self._resolve_fill()
        if self.kind == 'pill':
            self._round_rect(1, 1, width - 1, height - 1, height / 2, fill=fill, outline=COLORS['border'], width=1)
        else:
            self._round_rect(1, 1, width - 1, height - 1, min(18.0, min(width, height) * 0.26), fill=fill, outline='')
        dy = 1 if self._pressed else 0
        self.create_text(width / 2, height / 2 + dy, text=self.text, fill=fg, font=self.font)

    def _schedule_redraw(self, _event: tk.Event | None=None) -> None:
        if self._idle_redraw is None:
            self._idle_redraw = self.after_idle(self._run_scheduled_redraw)

    def _run_scheduled_redraw(self) -> None:
        self._idle_redraw = None
        self.redraw()

    def _on_enter(self, _event: tk.Event) -> None:
        self._hover = True
        self.redraw()

    def _on_leave(self, _event: tk.Event) -> None:
        self._hover = False
        self._pressed = False
        self.redraw()

    def _on_press(self, _event: tk.Event) -> None:
        self._pressed = True
        self.redraw()

    def _on_release(self, event: tk.Event) -> None:
        was_pressed = self._pressed
        self._pressed = False
        self._hover = 0 <= event.x < self.winfo_width() and 0 <= event.y < self.winfo_height()
        self.redraw()
        if was_pressed:
            if self._hover:
                self.invoke()


class DisplayCard(tk.Canvas):
    '''Экран калькулятора: скруглённая карточка, строка состояния и поле ввода.'''

    def __init__(self, master: tk.Misc, *, status_var: tk.StringVar, display_var: tk.StringVar, family: str) -> None:
        super().__init__(master, bg=COLORS['bg'], highlightthickness=0, bd=0, height=150)
        self._family = family
        self._font_size = 26
        self.status_label = tk.Label(self, textvariable=status_var, anchor='e', bg=COLORS['panel'], fg=COLORS['muted'], font=(family, 10))
        self.display = tk.Entry(self, textvariable=display_var, justify='right', font=(family, self._font_size), state='readonly', readonlybackground=COLORS['panel'], bg=COLORS['panel'], fg=COLORS['text'], relief='flat', bd=0, highlightthickness=0, insertwidth=0, takefocus=0, selectbackground=COLORS['accent_bg'], selectforeground=COLORS['accent_fg'])
        self.bind('<Configure>', self._on_configure)

    def _on_configure(self, event: tk.Event) -> None:
        self._layout(event.width, event.height)

    def _layout(self, width: int, height: int) -> None:
        if width <= 1 or height <= 1:
            return None
        self.delete('card')
        self._round_rect(1, 1, width - 1, height - 1, 16, fill=COLORS['panel'], outline=COLORS['border'], width=1, tags='card')
        pad = 18
        top = 14
        status_h = 20
        self.status_label.place(x=pad, y=top, width=max(width - 2 * pad, 10), height=status_h)
        entry_y = top + status_h + 2
        entry_h = max(height - entry_y - 16, 24)
        self.display.place(x=pad, y=entry_y, width=max(width - 2 * pad, 10), height=entry_h)

    def _round_rect(self, x1: float, y1: float, x2: float, y2: float, r: float, **kw):
        r = max(0.0, min(r, (x2 - x1) / 2, (y2 - y1) / 2))
        points = [x1 + r, y1, x2 - r, y1, x2, y1, x2, y1 + r, x2, y2 - r, x2, y2, x2 - r, y2, x1 + r, y2, x1, y2, x1, y2 - r, x1, y1 + r, x1, y1]
        return self.create_polygon(points, smooth=True, splinesteps=16, **kw)

    def fit_text(self, text: str) -> None:
        '''Уменьшает шрифт, чтобы длинное выражение помещалось целиком.'''

        length = len(text)
        if length <= 16:
            size = 26
        elif length <= 24:
            size = 22
        elif length <= 34:
            size = 19
        else:
            size = 16
        if size != self._font_size:
            self._font_size = size
            self.display.configure(font=(self._family, size))

    def theme_changed(self) -> None:
        self.configure(bg=COLORS['bg'])
        self.status_label.configure(bg=COLORS['panel'])
        self.display.configure(readonlybackground=COLORS['panel'], bg=COLORS['panel'], fg=COLORS['text'], selectbackground=COLORS['accent_bg'], selectforeground=COLORS['accent_fg'])
        self._layout(self.winfo_width(), self.winfo_height())


class CalculatorApp:
    '''Окно калькулятора: экран, строка состояния и сетка кнопок.'''

    def __init__(self, root: tk.Tk) -> None:
        self.root = root
        self.calc = Calculator()
        self.tokens = []
        self.just_evaluated = False
        self._status_text = ''
        self._status_is_error = False
        self._display_text = ''
        self._scroll_job = None
        self._family = _pick_family(root)
        self.theme_name = _load_theme()
        COLORS.clear()
        COLORS.update(THEMES[self.theme_name])
        root.title('Калькулятор')
        _set_window_icon(root)
        root.geometry('390x600')
        root.minsize(320, 500)
        root.configure(bg=COLORS['bg'])
        self._build_widgets()
        self._update_theme_button()
        root.bind('<Key>', self.on_key)

    def _kind_for(self, action: str) -> str:
        if action == '=':
            return 'accent'
        if action in ('C', '⌫'):
            return 'clear'
        if action in ('(', ')', '/', '*', '-', '+', '^', '%', '^2', 'sqrt(', 'π'):
            return 'op'
        return 'digit'

    def _button_font(self, label: str, action: str):
        if action == '=':
            return self._family, 18, 'bold'
        if label in ('√', 'x²', '⌫', 'C'):
            return self._family, 14
        return self._family, 15

    def _build_widgets(self) -> None:
        self.root.columnconfigure(0, weight=1)
        self.root.rowconfigure(2, weight=1)
        header = tk.Frame(self.root, bg=COLORS['bg'])
        header.grid(row=0, column=0, sticky='ew', padx=20, pady=(14, 10))
        header.columnconfigure(0, weight=1)
        self.header = header
        self.title_label = tk.Label(header, text='Калькулятор', bg=COLORS['bg'], fg=COLORS['muted'], font=(self._family, 11), anchor='w')
        self.title_label.grid(row=0, column=0, sticky='w')
        self.theme_button = RoundButton(header, text='', command=self.toggle_theme, kind='pill', font=(self._family, 10), width=118, height=30)
        self.theme_button.grid(row=0, column=1, sticky='e')
        self.status_var = tk.StringVar(value='')
        self.display_var = tk.StringVar(value='')
        self.card = DisplayCard(self.root, status_var=self.status_var, display_var=self.display_var, family=self._family)
        self.card.grid(row=1, column=0, sticky='ew', padx=16)
        self.display = self.card.display
        self.status_label = self.card.status_label
        self.pad = tk.Frame(self.root, bg=COLORS['bg'])
        self.pad.grid(row=2, column=0, sticky='nsew', padx=14, pady=(12, 16))
        self.buttons = {}
        for r, row in enumerate(BUTTONS):
            self.pad.rowconfigure(r, weight=1, uniform='rows')
            for c, (label, action) in enumerate(row):
                self.pad.columnconfigure(c, weight=1, uniform='cols')
                button = RoundButton(self.pad, text=label, command=(lambda text=label: self.press(text)), kind=self._kind_for(action), font=self._button_font(label, action))
                button.grid(row=r, column=c, sticky='nsew', padx=4, pady=4)
                self.buttons[label] = button

    def _theme_button_text(self) -> str:
        if self.theme_name == 'light':
            return '☾ Тёмная'
        return '☀ Светлая'

    def _update_theme_button(self) -> None:
        self.theme_button.set_text(self._theme_button_text())

    def toggle_theme(self) -> None:
        self._apply_theme('dark' if self.theme_name == 'light' else 'light', save=True)

    def _apply_theme(self, name: str, save: bool=False) -> None:
        self.theme_name = name
        COLORS.clear()
        COLORS.update(THEMES[name])
        self.root.configure(bg=COLORS['bg'])
        self.header.configure(bg=COLORS['bg'])
        self.pad.configure(bg=COLORS['bg'])
        self.title_label.configure(bg=COLORS['bg'], fg=COLORS['muted'])
        self.status_label.configure(bg=COLORS['panel'], fg=COLORS['error'] if self._status_is_error else COLORS['muted'])
        self.card.theme_changed()
        self.theme_button.theme_changed()
        self._update_theme_button()
        for button in self.buttons.values():
            button.theme_changed()
        if save:
            _save_theme(name)

    def press(self, key: str) -> None:
        '''Обрабатывает нажатие кнопки (по надписи) или клавиши (по символу).'''

        token = LABEL_TO_TOKEN.get(key, key)
        if token == 'C':
            self.tokens = []
            self.just_evaluated = False
            self._refresh()
            self._set_status('')
            return
        if token == '⌫':
            if self.just_evaluated:
                self.tokens = []
                self.just_evaluated = False
            elif self.tokens:
                self.tokens.pop()
            self._refresh()
            self._set_status('')
            return
        if token == '=':
            self.evaluate()
            return
        self._insert(token)

    def _insert(self, token: str) -> None:
        if self.just_evaluated:
            if token == ')':
                return
            if token not in OPERATOR_TOKENS:
                self.tokens = []
            self.just_evaluated = False
        self.tokens.append(token)
        self._refresh()
        self._set_status('')

    def evaluate(self) -> None:
        expr = ''.join(self.tokens)
        if not expr.strip():
            return
        try:
            value = self.calc.evaluate(expr)
        except CalcError as exc:
            self._set_status(f'Ошибка: {exc.message}', error=True)
            return
        self.calc.variables['ans'] = value
        text = format_result(value)
        self._set_status(f'{self._pretty()} =')
        self.tokens = [text]
        self.just_evaluated = True
        self._refresh()

    def on_key(self, event: tk.Event) -> str | None:
        '''Клавиатура: цифры и знаки — как кнопки, Enter — «=», Esc — «C».'''

        if event.state & 4:
            keysym = str(getattr(event, 'keysym', '')).lower()
            char = str(getattr(event, 'char', '')).lower()
            if keysym == 't' or char == 't' or getattr(event, 'keycode', None) == 84:
                self.toggle_theme()
                return 'break'
            return
        if event.keysym in ('Return', 'KP_Enter'):
            self.press('=')
            return 'break'
        if event.keysym == 'BackSpace':
            self.press('⌫')
            return 'break'
        if event.keysym in ('Escape', 'Delete'):
            self.press('C')
            return 'break'
        char = getattr(event, 'char', '')
        if char == '=':
            self.press('=')
            return 'break'
        if len(char) == 1 and char in KEY_CHARS:
            self.press(char)
            return 'break'
        return None

    def _pretty(self) -> str:
        return ''.join((PRETTY.get(token, token) for token in self.tokens))

    def _refresh(self) -> None:
        text = self._pretty()
        if text == self._display_text:
            return
        self._display_text = text
        self.display_var.set(text)
        self.card.fit_text(text)
        if self._scroll_job is None:
            self._scroll_job = self.display.after_idle(self._scroll_to_end)

    def _scroll_to_end(self) -> None:
        self._scroll_job = None
        try:
            self.display.xview_moveto(1.0)
        except tk.TclError:
            pass

    def _set_status(self, text: str, error: bool=False) -> None:
        if text == self._status_text and error == self._status_is_error:
            return
        self._status_text = text
        self._status_is_error = error
        self.status_var.set(text)
        self.status_label.configure(fg=COLORS['error'] if error else COLORS['muted'])


def main() -> None:
    root = tk.Tk()
    CalculatorApp(root)
    root.mainloop()

if __name__ == '__main__':
    main()
