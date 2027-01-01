use clap::{CommandFactory, Parser};
use clap_complete::{Generator, generate};
use color_eyre::config::{HookBuilder, Theme};
use color_eyre::eyre::Result;
use onefetch::cli::Cli;
use onefetch::config::Config;
use onefetch::data::manifest::ManifestType;
use onefetch::data::{FieldKind, build_info};
use onefetch::language::Language;
use onefetch::options;
use onefetch::render::Printer;
use std::io;
use strum::{EnumMessage, IntoEnumIterator};

fn main() -> Result<()> {
    install_error_hook()?;

    let cli = Cli::parse();

    if cli.other.list_languages {
        print_supported_languages();
        return Ok(());
    }

    if cli.other.list_manifest_types {
        print_supported_manifest_types();
        return Ok(());
    }

    if cli.other.list_fields {
        print_fields();
        return Ok(());
    }

    if let Some(generator) = cli.developer.completion {
        print_completions(generator);
        return Ok(());
    }

    let config = Config::load(cli.other.config.as_deref())?;

    let (info_options, render_options) = options::new(cli, config)?;

    let info = build_info(&info_options)?;

    let printer = Printer::new(info, &render_options)?;

    let mut writer = io::BufWriter::new(anstream::stdout());

    printer.print(&mut writer)?;

    Ok(())
}

fn print_supported_languages() {
    for l in Language::iter() {
        println!("{l}");
    }
}

fn print_supported_manifest_types() {
    for p in ManifestType::iter() {
        println!("{p}");
    }
}

fn print_fields() {
    for f in FieldKind::iter() {
        println!("{f:<20} : {}", f.get_message().unwrap());
    }
}

fn print_completions<G: Generator>(generator: G) {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();
    generate(generator, &mut cmd, name, &mut io::stdout());
}

fn install_error_hook() -> Result<()> {
    let mut builder = HookBuilder::default();
    if anstream::stderr().current_choice() == anstream::ColorChoice::Never {
        builder = builder.theme(Theme::new());
    }
    builder.install()
}
