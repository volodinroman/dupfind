# dupfind

`dupfind` is a multi-threaded Rust command-line tool that finds duplicate files by comparing file hash values.

It scans a directory recursively, hashes files with SHA-256, groups files with identical hashes, and prints duplicates in numbered groups:

```text
Duplicates 1:
  path\to\file1
  path\to\file2

Duplicates 2:
  ...
```

## Features

- Multi-threaded hashing (`rayon`)
- Recursive file scanning
- SHA-256 content hashing
- Green progress bar while scanning
- Optional extension filter
- Optional output to a text file

## Build

Requirements:

- Rust toolchain installed (`rustc`, `cargo`)

From the project root:

```powershell
cargo build --release
```

The binary will be created at:

`target\release\dupfind.exe`

Optional copy to a local `build` folder:

```powershell
New-Item -ItemType Directory -Force build | Out-Null
Copy-Item .\target\release\dupfind.exe .\build\dupfind.exe -Force
```

## Usage

```text
dupfind [path] [--ext <list>]... [--out <file.txt>]
```

- `path` (optional): directory to scan. Default is current directory (`.`).
- `--ext <list>` (optional): scan only files with these extensions.
  - You can pass comma-separated values: `--ext jpg,png,txt`
  - You can repeat the argument: `--ext jpg --ext png`
  - Case-insensitive; `jpg` and `.jpg` are treated the same.
- `--out <file.txt>` (optional): write results to a text file.
  - When `--out` is used, duplicate groups are not printed to console.
  - Console output only shows a confirmation message.

## Examples

Scan current directory:

```powershell
.\build\dupfind.exe
```

Scan a specific directory:

```powershell
.\build\dupfind.exe "D:\Data"
```

Scan only images:

```powershell
.\build\dupfind.exe "D:\Data" --ext jpg,png
```

Save results to file:

```powershell
.\build\dupfind.exe "D:\Data" --ext jpg,png --out "C:\Temp\duplicates.txt"
```

## Notes

- The tool does not create temporary files during scanning.
- It only reads files and computes hashes in memory.
- If `--out` is provided, it creates or overwrites only the specified output file.
