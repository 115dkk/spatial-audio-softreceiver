#![forbid(unsafe_code)]

mod issue;
mod pace;
mod scenes;
mod shoot;
mod show;
mod steps;

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use screen_kit::Scheme;
use ssr_types::app::{Language, Skin};

use scenes::{
    LANGUAGES, SCENES, SKINS, Scenario, Shot, language_id, scheme_id, skin_id, skin_name,
};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Shoot {
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_parser = parse_skin)]
        skin: Vec<Skin>,
        #[arg(long, value_parser = parse_scene)]
        scene: Vec<&'static Scenario>,
        #[arg(long, value_parser = parse_language)]
        language: Option<Language>,
        #[arg(long, value_parser = parse_scheme)]
        scheme: Option<Scheme>,
        #[arg(long)]
        jobs: Option<NonZeroUsize>,
    },
    Check {
        #[arg(long)]
        shots: PathBuf,
    },
    Issue {
        #[arg(long)]
        shots: PathBuf,
        #[arg(long, value_parser = parse_skin)]
        skin: Skin,
        #[command(flatten)]
        links: issue::Links,
        #[arg(long)]
        out: PathBuf,
    },
    Skins,
    /// What a frame costs the processor while the meters move.
    Pace {
        #[arg(long, value_parser = parse_skin)]
        skin: Vec<Skin>,
        #[arg(value_parser = parse_scene, required = true)]
        scene: Vec<&'static Scenario>,
    },
    Show {
        #[arg(value_parser = parse_scene)]
        scene: &'static Scenario,
        #[arg(long, value_parser = parse_skin, default_value = "standard")]
        skin: Skin,
        #[arg(long, value_parser = parse_language, default_value = "ko")]
        language: Language,
        #[arg(long, value_parser = parse_scheme, default_value = "light")]
        scheme: Scheme,
    },
}

fn parse_skin(value: &str) -> Result<Skin, String> {
    SKINS
        .into_iter()
        .find(|&s| skin_id(s) == value)
        .ok_or_else(|| format!("unknown skin {value}"))
}

fn parse_language(value: &str) -> Result<Language, String> {
    LANGUAGES
        .into_iter()
        .find(|&l| language_id(l) == value)
        .ok_or_else(|| format!("unknown language {value}"))
}

fn parse_scheme(value: &str) -> Result<Scheme, String> {
    [Scheme::Light, Scheme::Dark]
        .into_iter()
        .find(|&s| scheme_id(s) == value)
        .ok_or_else(|| format!("unknown scheme {value}"))
}

fn parse_scene(value: &str) -> Result<&'static Scenario, String> {
    SCENES
        .iter()
        .find(|s| s.name == value)
        .ok_or_else(|| format!("unknown scene {value}"))
}

fn run(command: Command) -> Result<()> {
    scenes::validate()?;
    match command {
        Command::Shoot {
            out,
            skin,
            scene,
            language,
            scheme,
            jobs,
        } => {
            let mut shots = scenes::shots();
            shots.retain(|s| {
                (skin.is_empty() || skin.contains(&s.skin))
                    && (scene.is_empty() || scene.iter().any(|c| c.name == s.scene.name))
                    && language.is_none_or(|l| s.language == l)
                    && scheme.is_none_or(|p| s.scheme == p)
            });
            let jobs = jobs.unwrap_or_else(|| {
                std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN)
            });
            shoot::run(&out, &shots, jobs.get())?;
        }
        Command::Check { shots } => issue::check(&shots)?,
        Command::Issue {
            shots,
            skin,
            links,
            out,
        } => issue::write(&shots, skin, links, &out)?,
        Command::Skins => {
            for skin in SKINS {
                println!("{}\t{}", skin_id(skin), skin_name(skin));
            }
        }
        Command::Pace { skin, scene } => {
            let mut shots = scenes::shots();
            shots.retain(|s| {
                (skin.is_empty() || skin.contains(&s.skin))
                    && scene.iter().any(|c| c.name == s.scene.name)
                    && s.language == Language::Ko
                    && s.scheme == Scheme::Light
            });
            pace::run(&shots)?;
        }
        Command::Show {
            scene,
            skin,
            language,
            scheme,
        } => {
            ensure!(
                scene.steps(skin).is_some(),
                "{} has no {} scene",
                skin_id(skin),
                scene.name
            );
            show::run(Shot {
                scene,
                skin,
                language,
                scheme,
            })?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ssr-gallery: {error:#}");
            ExitCode::FAILURE
        }
    }
}
