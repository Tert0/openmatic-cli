# openmatic-cli
FOSS Configuration tool for [PROGmatic](https://eurotronic.org/wp-content/uploads/2024/06/600040-02_PROGmatic_BAL_A4_EN_20241021.pdf)-compatible heating thermostats running on Linux.

## Features
- Read/write PROGmatic profiles to/from the PROGmatic device
- Parse PROGmatic profile files and show a summary in the CLI
- Convert human-friendly [OPENmatic](#openmatic-format)(see below for examples) files to PROGmatic files
- Convert PROGmatic files to human-friendly [OPENmatic](#openmatic-format) files
## Commands
```
Usage: openmatic-cli <COMMAND>

Commands:
  info         Summarize a PROGmatic profile (either from PROGmatic or from a file)
  dump         Dump a PROGmatic profile from the device to a file
  flash        Flash a PROGmatic profile from a file to the device
  import       Import an OPENmatic file and save it as a PROGmatic file
  export       Export a PROGmatic file and save it as an OPENmatic file
  completions  Generate shell completions
  help         Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```
### Examples
- `openmatic-cli info --show-schedule --show-vacations`
- `openmatic-cli flash MyProfile.dat --check --verify --updatime-timestamp`
- `openmatic-cli import MyProfile.json MyProfile.dat --force`
- `openmatic-cli export MyProfile.dat MyProfile.json --force`
## OPENmatic Format
OPENmatic is a human-friendly representation of a PROGmatic profile using JSON.
### Example
Note: Specifying the current `datetime` is optional, and in most cases it is better to use the `--update-timestamp` flag of the `flash` command to use the system datetime at the moment of writing to the PROGmatic device.
```json
{
  "datetime": "15:32 09.01.2026",
  "rooms": [
    {
      "name": "My Room",
      "schedule": {
        "Monday": [
          {
            "start": "00:00",
            "end": "8:20"
          },
          {
            "start": "13:30",
            "end": "14:45"
          },
          {
            "start": "21:30",
            "end": "24:00"
          }
        ],
        "Wednesday": [
          {
            "start": "6:30",
            "end": "7:30"
          }
        ]
      },
      "vacations": [
        {
          "start": "11:00 15.01.2026",
          "end": "18:30 20.02.2026",
          "temperature": 15
        }
      ],
      "child_lock": false,
      "temperature_low": 18,
      "temperature_high": 22,
      "temperature_offset": 0.5
    }
  ]
}
```
## Usage
```bash
nix shell git+https://codeberg.org/Tert0/openmatic-cli
```
**Note:** Without the udev rules installed, you may need to run the program as root when interacting with the PROGmatic device
### NixOS
1. Add this Git repository as an input to your `flake.nix`
2. Add the following to your NixOS configuration:
```nix
{
    environment.systemPackages = [ openmatic-cli ];
    # add udev rules to access the PROGmatic device without root access
    services.udev.packages = [ openmatic-cli ];
}
```
### Non-NixOS
1. Either use the Nix package manager to run/install `openmatic-cli` or compile it using `cargo build --release`.
2. (Optional) To access the PROGmatic device without root access, copy the udev rule from `udev/72-openmatic.rules` into `/etc/udev/rules.d/72-openmatic.rules`.