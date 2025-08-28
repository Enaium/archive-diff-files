# Archive Diff Files

A command-line tool that archives files changed in a specific Git commit into a zip file.

## Overview

This utility helps you create a zip archive containing only the files that were added, modified, or copied in a specific Git commit. This can be useful for:

- Creating patch packages
- Sharing only changed files with team members
- Backing up specific changes
- Deploying only modified files to a server

## Installation

### Prerequisites

- Rust and Cargo installed
- Git installed and available in your PATH

### Building from source

```bash
# Clone the repository
git clone https://github.com/yourusername/archive-diff-files.git
cd archive-diff-files

# Build the project
cargo build --release

# The binary will be available at target/release/archive-diff-files
```

## Usage

```bash
archive-diff-files -c <COMMIT> [-i <INPUT>] [-o <OUTPUT>]
```

### Arguments

- `-c, --commit <COMMIT>`: Required. The Git commit hash to compare against.
- `-i, --input <INPUT>`: Optional. The Git repository directory. Defaults to the current directory.
- `-o, --output <OUTPUT>`: Optional. The directory where the zip file will be saved. Defaults to the current directory.
- `-h, --help`: Show help information.
- `-V, --version`: Show version information.

### Example

```bash
# Archive files changed in the latest commit
archive-diff-files -c HEAD

# Archive files changed in a specific commit
archive-diff-files -c abc123def456

# Specify input and output directories
archive-diff-files -c HEAD -i /path/to/repo -o /path/to/output
```

## How It Works

1. Uses Git's `diff-tree` command to identify files that were added, copied, or modified in the specified commit
2. Creates a temporary directory
3. Copies the identified files to the temporary directory, preserving their directory structure
4. Creates a zip archive (`changes.zip`) containing all the files from the temporary directory
5. Saves the zip file to the specified output directory

## License

[MIT License](LICENSE)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.