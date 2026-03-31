# menubar-autohide

Auto-hides the macOS menu bar when an external display is connected. Shows it again when you're on the built-in display only.

Uses `CGDisplayRegisterReconfigurationCallback` for instant detection (no polling) and toggles the setting via AppleScript.

## Install (Nix flake)

```nix
inputs.menubar-autohide.url = "github:andrewgazelka/menubar-autohide";
```

Run as a launchd agent with `KeepAlive = true` and `RunAtLoad = true`.

## Install (cargo)

```bash
cargo install --git https://github.com/andrewgazelka/menubar-autohide
menubar-autohide # runs in foreground
```
