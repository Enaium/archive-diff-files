/*
 * Copyright (c) 2025 Enaium
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

use clap::{Command, arg};
use std::env::temp_dir;
use std::fs;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::SystemTime;
use zip::write::FileOptions;
use zip::{CompressionMethod, ZipWriter};

fn cli() -> Command {
    Command::new("archive-diff-files")
        .about("Archive diff files for git")
        .version("0.1.0")
        .author("Enaium")
        .arg(arg!(-i --input <INPUT> "Work directory").default_value("."))
        .arg(arg!(-o --output <OUTPUT> "Output directory").default_value("."))
        .arg(arg!(-c --commit <COMMIT> "Revision number").required(true))
        .arg_required_else_help(true)
}

fn main() {
    let args = cli().get_matches();
    let input = args.get_one::<String>("input").unwrap();
    let output = args.get_one::<String>("output").unwrap();
    let commit = args.get_one::<String>("commit").unwrap();

    match std::process::Command::new("git")
        .current_dir(Path::new(input.as_str()))
        .args(&[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "-r",
            "--diff-filter=ACM",
            commit,
        ])
        .output()
    {
        Ok(o) => {
            let out = std::str::from_utf8(&o.stdout).unwrap();
            if out == "" {
                println!("No changes");
            } else {
                let temp_dir = temp_dir().join(format!(
                    "archive-diff-files-{}",
                    SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap()
                        .as_secs()
                ));
                fs::create_dir(&temp_dir).unwrap();
                out.split("\n").for_each(|file| {
                    if !file.trim().is_empty() {
                        let diff_file = &Path::new(input.as_str()).join(file.trim());
                        let out_file = &temp_dir.join(file.trim());
                        fs::create_dir_all(out_file.parent().unwrap()).unwrap();
                        match fs::copy(diff_file, out_file) {
                            Ok(_) => {}
                            Err(_) => {
                                println!(
                                    "Failed to copy file {} to {}",
                                    diff_file.display(),
                                    out_file.display()
                                );
                            }
                        }
                    }
                });

                let zip_path = Path::new(output.as_str()).join("changes.zip");
                let zip_file = File::create(&zip_path).unwrap();
                zip_dir(&temp_dir, zip_file).unwrap();
            }
        }
        Err(_) => {}
    }
}

fn zip_dir(src_dir: &Path, target: File) -> zip::result::ZipResult<()> {
    let mut zip = ZipWriter::new(target);
    let options: FileOptions<()> = FileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o755);

    let mut buffer = Vec::new();

    fn add_dir(
        path: &Path,
        base: &Path,
        zip: &mut ZipWriter<File>,
        options: FileOptions<()>,
        buffer: &mut Vec<u8>,
    ) -> zip::result::ZipResult<()> {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            let rel_path = path.strip_prefix(base).unwrap();

            let name_str = rel_path.to_string_lossy().replace("\\", "/");

            if path.is_file() {
                zip.start_file(&name_str, options)?;
                let mut f = File::open(path)?;
                f.read_to_end(buffer)?;
                zip.write_all(buffer)?;
                buffer.clear();
            } else if path.is_dir() {
                add_dir(&path, base, zip, options, buffer)?;
            }
        }
        Ok(())
    }

    add_dir(src_dir, src_dir, &mut zip, options, &mut buffer)?;
    zip.finish()?;
    Ok(())
}
