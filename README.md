# macos-control

![Badge](https://hitscounter.dev/api/hit?url=https%3A%2F%2Fgithub.com%2Fnoormohammedb%2Fmacos-control&label=Hits&icon=github&color=%23084298&message=&style=flat&tz=UTC)

Small Rust CLI to get and set macOS built-in display brightness and keyboard backlight (`0.0`–`1.0`).

## Build

```sh
cargo build --release
```

## Usage

```sh
# Read (defaults to both display and keyboard)
macos-control get            # alias: g
macos-control get display    # aliases: g d
macos-control get keyboard   # aliases: g k

# Set (0.0 to 1.0, prints the value read back from macOS)
macos-control set display 0.5   # alias: s d 0.5
macos-control set keyboard 0.3  # alias: s k 0.3

# Shell completions (bash, elvish, fish, powershell, zsh)
macos-control completions zsh > ~/.zfunc/_macos-control
```

## Notes

- Targets the **built-in display** and built-in keyboard (id `1`) only. External display support is currently commented out in `src/macos/display.rs`.
- Uses private macOS frameworks loaded dynamically at runtime (`DisplayServices.framework` and `CoreBrightness.framework` / `KeyboardBrightnessClient`) because Apple provides no public API for these controls on Apple Silicon. Not suitable for Mac App Store distribution.
- Keyboard brightness fades asynchronously, so the value read back immediately after `set keyboard` may briefly reflect an intermediate level.
- Tested on macOS 27.2.1 (`arm64`).
