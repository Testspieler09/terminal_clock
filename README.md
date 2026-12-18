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

| Clockface Type | Key Characteristics |
|---|---|
| **ColorClock** | You will provide LED coordinates for the ascii character that should be colored. Thus enabling a clockfaces with a static ASCII art. |
| **AnalogClock** (not yet implemented) | You will provide a static clockface and the center of it. The clock hands will be generated automatically. |
| **DigitalClock** (not yet implemented) | Similar to the ColorClock but enabling to hide the inactive parts of the ascii art. |

**Possible Usage Modes:**
- Normal Clock
- Timer
- Stopwatch
- Pomodoro

It furthermore supports mouse events, color themes, quotes and runtime settings updates.

## Configuration
...

## Design Decisions

- **No blinking separator:** The `:` separator never blinks. A separate timer would add unnecessary CPU wakeups, while tying blinking to the refresh rate would produce inconsistent timing.
- **No Nerd Fonts:** Default clock faces use only standard characters and widely available fonts to ensure compatibility across terminals.
