# Terminal Clock

<!-- TODO: Insert Product image here -->

The highly customizable tui clock inspired by the UX and design of [btop](https://github.com/aristocratos/btop).
Written by a human for human.

> [!NOTE]
> For anyone not familiar with how terminal apps work under the hood: this program is purely cosmetic,
> and like any other app running alongside your daily tools,
> it uses CPU cycles and some RAM—which draws battery.
> Just keep this in mind if your device is already struggling with battery life.

## Features

Three main clock configurations:

<!-- TODO: make it an overview table -->
- ColorClock
- AnalogClock
- DigitalClock


Possible Usage Modes:
- Normal Clock
- Timer
- Stopwatch
- Pomodoro

It furthermore supports mouse events, color themes and quotes.

## Configuration
...

## Design Decisions

* **No blinking separator option:** Unlike physical digital clocks, the separator (`:`) does not blink by default, and no configuration or flag is planned to enable it. Because the clock supports a configurable refresh rate, tying a blink cycle to redraw intervals would result in inconsistent timing across different configurations—or require running a separate sub-second timer loop that unnecessarily increases CPU wakeups for a purely cosmetic effect.
