//! Punkt wejścia aplikacji terminalowej.

use cellular_automata::automata::{brians_brain, game_of_life, langtons_ant};
use cellular_automata::cell::Cell;
use cellular_automata::rule::Rule;
use cellular_automata::{BoardOptions, EdgeMode, Error, Simulation};
use std::ffi::{OsStr, OsString};
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;
use std::thread;
use std::time::Duration;

const HELP: &str = "Symulator automatów komórkowych\n\
    \nUżycie: cellular-automata [opcje]\n\
    \nOpcje:\n\
      --rule life|brain|ant  Reguła (domyślnie life)\n\
      --pattern PLIK        Opcjonalny wzorzec startowy\n\
      --width LICZBA        Szerokość planszy (domyślnie 40)\n\
      --height LICZBA       Wysokość planszy (domyślnie 20)\n\
      --edge dead|wrap      Tryb krawędzi (domyślnie dead)\n\
      --steps LICZBA        Liczba kroków (domyślnie 100)\n\
      --delay-ms LICZBA     Opóźnienie między klatkami (domyślnie 100)\n\
      -h, --help            Wyświetl tę pomoc\n";

enum RuleChoice {
    Life,
    Brain,
    Ant,
}

struct Args {
    rule: RuleChoice,
    pattern: Option<PathBuf>,
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    steps: usize,
    delay_ms: u64,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            rule: RuleChoice::Life,
            pattern: None,
            width: 40,
            height: 20,
            edge_mode: EdgeMode::Dead,
            steps: 100,
            delay_ms: 100,
        }
    }
}

impl Args {
    fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<Option<Self>, String> {
        let mut args = Self::default();
        while let Some(argument) = arguments.next() {
            let flag = argument.to_str().ok_or("Nieprawidłowa nazwa opcji.")?;
            if matches!(flag, "-h" | "--help") {
                return Ok(None);
            }
            let value = arguments
                .next()
                .ok_or_else(|| format!("Brak wartości dla {flag}."))?;
            args.set_option(flag, value)?;
        }
        if args.width == 0 || args.height == 0 {
            return Err("Szerokość i wysokość muszą być dodatnie.".into());
        }
        Ok(Some(args))
    }

    fn set_option(&mut self, flag: &str, value: OsString) -> Result<(), String> {
        match flag {
            "--rule" => {
                self.rule = match value.to_str() {
                    Some("life") => RuleChoice::Life,
                    Some("brain") => RuleChoice::Brain,
                    Some("ant") => RuleChoice::Ant,
                    _ => return Err("Reguła musi mieć wartość life, brain albo ant.".into()),
                }
            }
            "--edge" => {
                self.edge_mode = match value.to_str() {
                    Some("dead") => EdgeMode::Dead,
                    Some("wrap") => EdgeMode::Wrap,
                    _ => return Err("Tryb krawędzi musi mieć wartość dead albo wrap.".into()),
                }
            }
            "--pattern" => self.pattern = Some(PathBuf::from(value)),
            "--width" => self.width = parse_number(flag, &value)?,
            "--height" => self.height = parse_number(flag, &value)?,
            "--steps" => self.steps = parse_number(flag, &value)?,
            "--delay-ms" => self.delay_ms = parse_number(flag, &value)?,
            _ => return Err(format!("Nieznana opcja {flag:?}.")),
        }
        Ok(())
    }
}

fn parse_number<T: FromStr>(flag: &str, value: &OsStr) -> Result<T, String> {
    value
        .to_str()
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| {
            format!("Opcja {flag} wymaga nieujemnej liczby całkowitej w obsługiwanym zakresie.")
        })
}

fn main() -> ExitCode {
    match Args::parse(std::env::args_os().skip(1)) {
        Ok(None) => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(Some(args)) => match run(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("{error} Użyj --help, aby zobaczyć opcje.");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Error> {
    let options = BoardOptions {
        width: args.width,
        height: args.height,
        edge_mode: args.edge_mode,
        pattern: args.pattern.as_deref(),
    };
    match args.rule {
        RuleChoice::Life => play(&mut game_of_life::start(&options)?, args),
        RuleChoice::Brain => play(&mut brians_brain::start(&options)?, args),
        RuleChoice::Ant => play(&mut langtons_ant::start(&options)?, args),
    }
}

fn play<C: Cell, R: Rule<C>>(simulation: &mut Simulation<C, R>, args: &Args) -> Result<(), Error> {
    let mut output = io::stdout().lock();
    let interactive = output.is_terminal();
    let delay = Duration::from_millis(args.delay_ms);
    for step in 0..=args.steps {
        if interactive {
            write!(output, "\x1b[2J\x1b[H")?;
        }
        writeln!(output, "Pokolenie {}", simulation.generation())?;
        let grid = simulation.grid();
        if interactive {
            write!(output, "{grid:#}")?;
        } else {
            write!(output, "{grid}")?;
        }
        output.flush()?;
        if step == args.steps {
            break;
        }
        thread::sleep(delay);
        simulation.step()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_option() {
        let cli = [
            "--rule",
            "ant",
            "--pattern",
            "moja plansza.txt",
            "--width",
            "5",
            "--height",
            "7",
            "--edge",
            "wrap",
            "--steps",
            "3",
            "--delay-ms",
            "0",
        ];
        let args = Args::parse(cli.into_iter().map(OsString::from))
            .expect("Oczekiwano poprawnych argumentów")
            .expect("Oczekiwano polecenia uruchomienia");
        assert!(matches!(args.rule, RuleChoice::Ant));
        assert!(matches!(args.edge_mode, EdgeMode::Wrap));
        assert_eq!(args.pattern, Some(PathBuf::from("moja plansza.txt")));
        assert_eq!(
            (args.width, args.height, args.steps, args.delay_ms),
            (5, 7, 3, 0)
        );
    }
}
