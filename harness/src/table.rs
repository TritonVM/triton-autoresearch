//! The table of measurements of one machine, in the file
//! `measurements/<alias>.md` of this repository.
//!
//! Every measurement is one row of the table of the machine it was taken on.
//! The file starts with the record of the machine, followed by the table. The
//! command `measure` appends a row only if the record of the machine it runs
//! on equals the record in the file, except that the RAM size may differ by
//! up to 1 %. All rows of one file are therefore
//! comparable, as `AUTORESEARCH.md`, section *Measurement Procedure*, item 1,
//! requires. If the record changes, for example after a kernel update, the
//! driver chooses a new alias.
//!
//! # Columns
//!
//! | Column | Contents |
//! | :--- | :--- |
//! | `#` | The number of the row, starting at 1. The command `compare` refers to rows by their number. |
//! | Date | Date and time of the measurement, `YYYY-MM-DD HH:MM`. |
//! | commits (tvm/tl/tf/th) | The commits of triton-vm (tvm), tasm-lib (tl), twenty-first (tf) and this repository, which fixes the harness (th), in that order: `<commit> / <commit> / <commit> / <commit>`. Each commit has 8 hexadecimal digits, with the suffix `-dirty` if tracked files differ from it. |
//! | Time, caching (s) to Proof size (bytes) | Five of the six metrics, the fields of [`Metrics`] in their order. Each time cell also holds the clock speed in parentheses (see below). |
//! | Max rows | The sixth metric: the largest of the nine table heights. |
//! | log2 PH | The base-2 logarithm of the padded height, which is Max rows rounded up to a power of two ([`measure::padded_height`]). Derived from Max rows; reading a row back ignores it. |
//! | Prog to U32 | The nine table heights of the workload's execution trace, abbreviated as [`TABLES`] lists them. |
//!
//! # Clock speed
//!
//! Each time cell reads `<seconds> (<clock speed> Hz)`, for example
//! `86.62 (12105 Hz)`. The clock speed is the padded height of the workload
//! divided by the prover time: the number of padded trace rows the prover
//! handles per second. The padded height is the value of the column Max
//! rows rounded up to a power of two ([`measure::padded_height`]). The clock
//! speed is derived from the other cells, so reading a row back ignores it.

use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use tasm_lib::triton_vm::prelude::TableId;

use crate::machine;
use crate::machine::Commits;
use crate::machine::Machine;
use crate::measure;
use crate::measure::Measurement;
use crate::measure::Metrics;

/// The nine tables of Triton VM, in the order of their columns, with the
/// abbreviation that heads each column.
pub const TABLES: [(TableId, &str); 9] = [
    (TableId::Program, "Prog"),
    (TableId::Processor, "Proc"),
    (TableId::OpStack, "OpSt"),
    (TableId::Ram, "Ram"),
    (TableId::JumpStack, "JmpSt"),
    (TableId::Hash, "Hash"),
    (TableId::Cascade, "Casc"),
    (TableId::Lookup, "Lkup"),
    (TableId::U32, "U32"),
];

/// The columns before the nine table heights.
const LEADING_COLUMNS: [&str; 10] = [
    "#",
    "Date",
    "commits (tvm/tl/tf/th)",
    "Time, caching (s, clock Hz)",
    "Memory, caching (GB)",
    "Time, frugal (s, clock Hz)",
    "Memory, frugal (GB)",
    "Proof size (bytes)",
    "Max rows",
    "log2 PH",
];

const NUM_COLUMNS: usize = LEADING_COLUMNS.len() + TABLES.len();

/// The file that holds the table of the machine `alias`.
pub fn path(alias: &str) -> PathBuf {
    machine::repository_root()
        .join("measurements")
        .join(format!("{alias}.md"))
}

/// The lines above the table in the file of `machine`: a heading with the
/// alias, a list of the fields of the machine record, and a line that spells
/// out the abbreviations of the nine table columns.
pub fn machine_record(machine: &Machine) -> String {
    let table_names: Vec<String> = TABLES
        .iter()
        .map(|(table, abbreviation)| format!("{abbreviation} = {table:?}"))
        .collect();
    format!(
        "# Measurements on {}\n\n\
         - CPU: {}\n\
         - Cores: {}\n\
         - Threads: {}\n\
         - RAM: {} bytes\n\
         - Kernel: {}\n\
         - Transparent huge pages: `{}`\n\
         - Rayon threads: {}\n\
         - Compiler: {}\n\n\
         The commits are those of tvm = triton-vm, tl = tasm-lib, tf = twenty-first \
         and th = triton-autoresearch, which fixes the harness. log2 PH is the base-2 \
         logarithm of the padded height. The last nine columns are the table heights \
         of the workload: {}.\n\n",
        machine.alias,
        machine.cpu,
        machine.cores,
        machine.threads,
        machine.ram_bytes,
        machine.kernel,
        machine.transparent_hugepage,
        machine.rayon_threads,
        machine.rustc,
        table_names.join(", "),
    )
}

/// The header of the table: the line of column names and the line of
/// alignments.
pub fn column_header() -> String {
    let names: Vec<&str> = LEADING_COLUMNS
        .into_iter()
        .chain(TABLES.iter().map(|(_, abbreviation)| *abbreviation))
        .collect();
    let alignments: Vec<&str> = (0..NUM_COLUMNS)
        .map(|i| if (1..3).contains(&i) { ":---" } else { "---:" })
        .collect();
    format!(
        "| {} |\n| {} |\n",
        names.join(" | "),
        alignments.join(" | ")
    )
}

/// One line of the Markdown table: row number `number`, followed by the
/// cells of `measurement` in the order of the columns of the
/// [module documentation](self).
pub fn format_row(number: usize, measurement: &Measurement) -> String {
    let Measurement {
        date,
        commits,
        metrics,
        table_heights,
    } = measurement;
    let mut cells = vec![
        number.to_string(),
        date.clone(),
        [
            &commits.triton_vm,
            &commits.tasm_lib,
            &commits.twenty_first,
            &commits.harness,
        ]
        .map(String::as_str)
        .join(" / "),
        time_cell(metrics.time_caching, table_heights),
        format!("{:.2}", metrics.memory_caching),
        time_cell(metrics.time_frugal, table_heights),
        format!("{:.2}", metrics.memory_frugal),
        metrics.proof_size.to_string(),
        metrics.max_row_count.to_string(),
        measure::padded_height(table_heights).ilog2().to_string(),
    ];
    cells.extend(table_heights.iter().map(ToString::to_string));
    format!("| {} |\n", cells.join(" | "))
}

/// A time cell: `seconds` with two decimals, followed by the clock speed in
/// Hz, the padded height of the trace with `table_heights` divided by
/// `seconds`, rounded to an integer. See [Clock speed](self#clock-speed).
fn time_cell(seconds: f64, table_heights: &[usize; 9]) -> String {
    let clock_speed = measure::padded_height(table_heights) as f64 / seconds;
    format!("{seconds:.2} ({clock_speed:.0} Hz)")
}

/// The seconds of a time cell, without the clock speed that follows them.
fn seconds_of(cell: &str) -> &str {
    cell.split_once(' ').map_or(cell, |(seconds, _)| seconds)
}

/// Read one line of the Markdown table back into its row number and
/// measurement; the inverse of [`format_row`]. Fails if the line has the
/// wrong number of cells or a cell does not parse.
fn parse_row(line: &str) -> Result<(usize, Measurement), String> {
    let cells: Vec<&str> = line
        .trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect();
    if cells.len() != NUM_COLUMNS {
        return Err(format!("expected {NUM_COLUMNS} columns: {line}"));
    }
    fn parse<T: FromStr>(cell: &str) -> Result<T, String> {
        cell.parse()
            .map_err(|_| format!("cannot parse the cell `{cell}`"))
    }

    let mut table_heights = [0; TABLES.len()];
    for (height, cell) in table_heights
        .iter_mut()
        .zip(&cells[LEADING_COLUMNS.len()..])
    {
        *height = parse(cell)?;
    }
    let commits: Vec<&str> = cells[2].split(" / ").collect();
    let [triton_vm, tasm_lib, twenty_first, harness] = commits[..] else {
        return Err(format!("expected four commits: {}", cells[2]));
    };
    // Column 9, log2(padded height), is derived from column 8, Max rows.
    let measurement = Measurement {
        date: cells[1].to_string(),
        commits: Commits {
            triton_vm: triton_vm.to_string(),
            tasm_lib: tasm_lib.to_string(),
            twenty_first: twenty_first.to_string(),
            harness: harness.to_string(),
        },
        metrics: Metrics {
            time_caching: parse(seconds_of(cells[3]))?,
            memory_caching: parse(cells[4])?,
            time_frugal: parse(seconds_of(cells[5]))?,
            memory_frugal: parse(cells[6])?,
            proof_size: parse(cells[7])?,
            max_row_count: parse(cells[8])?,
        },
        table_heights,
    };
    Ok((parse(cells[0])?, measurement))
}

/// Append `measurement` to the table of `machine`, creating the file if it
/// does not exist, and return the number of the new row. Fails if the file
/// holds a different machine record, where the RAM size may differ by up to
/// 1 % ([`with_ram_of_file`]).
pub fn append(machine: &Machine, measurement: &Measurement) -> Result<usize, String> {
    let path = path(&machine.alias);
    let content = fs::read_to_string(&path).ok();
    let machine = match &content {
        Some(content) => with_ram_of_file(machine, content),
        None => machine.clone(),
    };
    let header = machine_record(&machine) + &column_header();
    let content = content.unwrap_or_else(|| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        header.clone()
    });
    let Some(rows) = content.strip_prefix(&header) else {
        return Err(format!(
            "The machine record in {} differs from the record of this machine:\n\n{header}\n\
             Choose a new alias.",
            path.display()
        ));
    };
    // Count rows the way `read` does, skipping blank lines, and start the new
    // row on a line of its own.
    let number = rows.lines().filter(|l| !l.trim().is_empty()).count() + 1;
    let separator = if content.ends_with('\n') { "" } else { "\n" };
    fs::write(
        &path,
        content.clone() + separator + &format_row(number, measurement),
    )
    .unwrap();
    Ok(number)
}

/// `machine` with the RAM size recorded in the table file `content`, if the
/// two sizes differ by at most 1 % of the file's; otherwise `machine`
/// unchanged.
///
/// The RAM size, `MemTotal` of `/proc/meminfo`, drifts by a few pages
/// between runs as the kernel reserves memory. Without this tolerance, the
/// record of the same machine would differ from the file's after such a
/// drift, and [`append`] would refuse the row.
fn with_ram_of_file(machine: &Machine, content: &str) -> Machine {
    let mut machine = machine.clone();
    let file_ram = content.lines().find_map(|line| {
        line.strip_prefix("- RAM: ")?
            .strip_suffix(" bytes")?
            .parse::<u64>()
            .ok()
    });
    if let Some(file_ram) = file_ram
        && 100 * file_ram.abs_diff(machine.ram_bytes) <= file_ram
    {
        machine.ram_bytes = file_ram;
    }
    machine
}

/// Read the file `measurements/<alias>.md`, and return its measurements, the
/// first row first.
/// Fails if the file does not exist, has no table header, has a line that
/// does not parse, or numbers its rows other than 1, 2, 3, and so on.
pub fn read(alias: &str) -> Result<Vec<Measurement>, String> {
    let path = path(alias);
    let content = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (_, table) = content
        .split_once(&column_header())
        .ok_or_else(|| format!("{}: no table header", path.display()))?;

    let mut measurements = vec![];
    for line in table.lines().filter(|l| !l.trim().is_empty()) {
        let (number, measurement) =
            parse_row(line).map_err(|e| format!("{}: {e}", path.display()))?;
        if number != measurements.len() + 1 {
            return Err(format!("{}: row {number} is out of order", path.display()));
        }
        measurements.push(measurement);
    }
    Ok(measurements)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_parse_back() {
        let measurement = Measurement {
            date: "2026-11-26 17:20".to_string(),
            commits: Commits {
                triton_vm: "adde141a".to_string(),
                tasm_lib: "8d0c3d7c".to_string(),
                twenty_first: "c1caeaf3".to_string(),
                harness: "e06374ff-dirty".to_string(),
            },
            metrics: Metrics {
                time_caching: 84.23,
                memory_caching: 57.14,
                time_frugal: 102.95,
                memory_frugal: 15.0,
                proof_size: 1111120,
                max_row_count: 309486,
            },
            table_heights: [
                112170, 293117, 226992, 309486, 293117, 264037, 65536, 256, 241449,
            ],
        };
        let (number, parsed) = parse_row(&format_row(7, &measurement)).unwrap();
        assert_eq!(number, 7);
        assert_eq!(parsed, measurement);
    }

    #[test]
    fn ram_may_differ_by_one_percent() {
        let machine = machine::this_machine("test", 1);
        let file = |ram: u64| format!("- RAM: {ram} bytes\n");
        let ram = machine.ram_bytes;
        assert_eq!(
            with_ram_of_file(&machine, &file(ram - 4096)).ram_bytes,
            ram - 4096
        );
        assert_eq!(with_ram_of_file(&machine, &file(ram / 2)).ram_bytes, ram);
    }
}
