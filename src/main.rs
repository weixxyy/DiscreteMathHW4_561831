#![forbid(unsafe_code)]
mod board;
mod codes;
mod hardware;
mod logic;
mod miter;
mod resolution;
mod sat;
mod versions;

use sat::Cnf;
use std::{env, fs, path::Path, process::ExitCode};

const TASKS: [(&str, &str); 13] = [
    ("1", "Три схемы насоса"),
    ("2", "Чертёж с дырами"),
    ("3", "Ящик без маркировки"),
    ("4", "Цепочка проверок"),
    ("5", "Сканер периметра"),
    ("6", "Журнал аварии"),
    ("7", "Чертёж с описанием"),
    ("8", "Телеметрия с орбиты"),
    ("9", "Маринер-9"),
    ("10", "Аудит процессора"),
    ("A", "Проверка четырёх LUT4 (A.4)"),
    ("B", "Книга чертежей"),
    ("C", "Декодер RISC-V"),
];
const HELP: &str = "dm4 — дискретная математика, работа № 4
  dm4 demo              все примеры (по умолчанию)
  dm4 task <1..10|A|B|C> один пример
  dm4 solve <путь.cnf>  решить КНФ в формате DIMACS
  dm4 export <каталог>  создать новый каталог с пятью КНФ
  dm4 help              справка";

fn show(label: &str, f: &Cnf) -> Option<Vec<i32>> {
    let model = f.solve();
    print!("{label}  p cnf {} {}  ", f.vars, f.clauses.len());
    if let Some(values) = &model {
        println!("SAT");
        print!("v ");
        for lit in values {
            print!("{lit} ");
        }
        println!("0");
    } else {
        println!("UNSAT");
    }
    model
}
fn task(key: &str) -> Result<(), String> {
    let &(id, title) = TASKS
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .ok_or_else(|| format!("Нет задания {key}. Допустимы 1–10, A, B, C."))?;
    println!("[{id}] {title}");
    match id {
        "1" | "2" | "3" | "4" => logic::demo(id),
        "5" => {
            for (name, f) in board::examples() {
                if let Some(m) = show(name, &f) {
                    let mines = m.into_iter().filter(|&x| x > 0).collect::<Vec<_>>();
                    println!("Мины по номерам клеток  {mines:?}");
                }
            }
            println!("Минимальные конфликты  {:?}", board::conflicts());
        }
        "6" => resolution::demo()?,
        "7" => {
            for (name, f) in miter::examples() {
                if let Some(m) = show(name, &f) {
                    let x = m[..4]
                        .iter()
                        .rev()
                        .map(|&v| if v > 0 { '1' } else { '0' })
                        .collect::<String>();
                    println!("Контрпример  {x}");
                }
            }
        }
        "8" => codes::telemetry(),
        "9" => codes::mariner(),
        "10" => hardware::processor(),
        "A" => hardware::check_luts(),
        "B" => versions::demo(),
        "C" => hardware::riscv(),
        _ => unreachable!(),
    }
    Ok(())
}
fn export(path: &Path) -> Result<(), String> {
    fs::create_dir(path).map_err(|e| format!("Нужна новая папка {}. {e}", path.display()))?;
    for (name, f) in board::examples().into_iter().chain(miter::examples()) {
        let file = path.join(format!("{name}.cnf"));
        fs::write(&file, f.dimacs()).map_err(|e| e.to_string())?;
        println!("{}", file.display());
    }
    Ok(())
}
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["demo"] => {
            for (i, (key, _)) in TASKS.iter().enumerate() {
                if i > 0 {
                    println!();
                }
                task(key)?;
            }
        }
        ["help" | "-h" | "--help"] => println!("{HELP}"),
        ["task", id] => task(id)?,
        ["solve", path] => {
            let input = fs::read_to_string(path).map_err(|e| format!("{path}. {e}"))?;
            show(path, &Cnf::parse(&input)?);
        }
        ["export", dir] => export(Path::new(dir))?,
        _ => return Err(HELP.into()),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_dimacs_and_exhaustive_model_counts() {
        let fixtures = [
            ("field", include_str!("../data/field.cnf"), 1),
            ("unique", include_str!("../data/unique.cnf"), 0),
            ("changed", include_str!("../data/changed.cnf"), 0),
            ("miter", include_str!("../data/miter.cnf"), 8),
            ("fixed", include_str!("../data/fixed.cnf"), 0),
        ];
        for ((key, f), (name, input, expected)) in board::examples()
            .into_iter()
            .chain(miter::examples())
            .zip(fixtures)
        {
            assert_eq!(key, name);
            assert_eq!(f, Cnf::parse(input).unwrap(), "{key}");
            assert_eq!(Cnf::parse(&f.dimacs()).unwrap(), f);
            let count = (0u32..1 << f.vars)
                .filter(|m| {
                    f.clauses.iter().all(|c| {
                        c.iter()
                            .any(|&v| (*m & (1 << (v.abs() - 1)) != 0) == (v > 0))
                    })
                })
                .count();
            assert_eq!(count, expected, "{key}");
            assert_eq!(f.solve().is_some(), count != 0);
        }
    }
}
