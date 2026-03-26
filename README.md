# wows-extract

Extract files from World of Warships `.idx`/`.pkg` archives with correct output directory handling.

This is a thin wrapper around the [wowsunpack](https://github.com/landaire/wows-toolkit) library that fixes a path handling bug where files with absolute paths in the archive (e.g., `/scripts/entities.xml`) would be extracted to the filesystem root instead of the specified output directory.

## Usage

```bash
wows-extract <idx-dir> <pkg-dir> <out-dir> <pattern>...
```

### Arguments

| Argument | Description |
|----------|-------------|
| `idx-dir` | Path to directory containing `.idx` index files |
| `pkg-dir` | Path to directory containing `.pkg` package files |
| `out-dir` | Output directory for extracted files |
| `pattern` | One or more glob patterns to match (e.g., `/scripts/**`) |

### Example

```bash
# Extract all script files from a WoWS installation
wows-extract \
  ./bin/12116141/idx/ \
  ./res_packages/ \
  ./output/ \
  '/scripts/**'
```

This extracts matching files to `./output/scripts/entities.xml`, `./output/scripts/entity_defs/Avatar.def`, etc.

## Installation

### Pre-built binaries

Download from [GitHub Releases](https://github.com/Monstrofil/wows-extract/releases).

### From source

```bash
cargo install --git https://github.com/Monstrofil/wows-extract
```

## Use in GitHub Actions

```yaml
- name: Download wows-extract
  run: |
    curl -fsSL https://github.com/Monstrofil/wows-extract/releases/latest/download/wows-extract-linux-x86_64.tar.gz \
      | tar xz -C /usr/local/bin/

- name: Extract scripts
  run: |
    wows-extract ./idx/ ./res_packages/ ./output/ '/scripts/**'
```

## License

MIT
