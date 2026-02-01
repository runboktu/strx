use clap::Parser;
use strx::{cli::Cli, input::InputSource, ops};

fn needs_input(cmd: &strx::cli::Commands) -> bool {
    !matches!(
        cmd,
        strx::cli::Commands::Genpass { .. }
            | strx::cli::Commands::Uuid { .. }
            | strx::cli::Commands::Ulid
            | strx::cli::Commands::Nanoid { .. }
    )
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if needs_input(&cli.command) {
        let input = InputSource::from_cli(cli.text, cli.file);

        if cli.by_lines {
            let lines = input.read_all()?;
            for line in lines {
                let output = execute_command(&cli.command, &line)?;
                println!("{}", output);
            }
        } else {
            let single = input.read_single()?;
            let output = execute_command(&cli.command, &single)?;
            println!("{}", output);
        }
    } else {
        let output = execute_command(&cli.command, "")?;
        println!("{}", output);
    }

    Ok(())
}

fn execute_command(cmd: &strx::cli::Commands, input: &str) -> anyhow::Result<String> {
    match cmd {
        strx::cli::Commands::Hash { algo, format } => {
            let algo: ops::hash::HashAlgorithm = (*algo).into();
            ops::hash::compute_hash(input, &algo, format).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Encode { format } => {
            ops::encode::encode(input, format).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Decode { format } => {
            ops::encode::decode(input, format).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Upper => {
            ops::transform::to_uppercase(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Lower => {
            ops::transform::to_lowercase(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Title => {
            ops::transform::to_title_case(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Snake => {
            ops::transform::to_snake_case(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Kebab => {
            ops::transform::to_kebab_case(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Camel => {
            ops::transform::to_camel_case(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Pascal => {
            ops::transform::to_pascal_case(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Constant => {
            ops::transform::to_constant_case(input).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Trim { start, end } => {
            ops::transform::trim(input, *start, *end).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Extract {
            pattern,
            group,
            all,
        } => ops::regex_ops::extract(input, pattern, *group, *all)
            .map_err(|e| anyhow::anyhow!("{}", e)),
        strx::cli::Commands::Replace { from, to, regex } => {
            ops::regex_ops::replace(input, from, to, *regex).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Sed { expr } => {
            ops::regex_ops::sed(input, expr).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Encrypt {
            cipher,
            key,
            nonce,
            aad,
        } => {
            let cipher: ops::crypto::CipherAlgorithm = (*cipher).into();
            ops::crypto::encrypt(input, &cipher, key, nonce.as_deref(), aad.as_deref())
                .map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Decrypt {
            cipher,
            key,
            nonce,
            tag,
            aad,
        } => {
            let cipher: ops::crypto::CipherAlgorithm = (*cipher).into();
            ops::crypto::decrypt(
                input,
                &cipher,
                key,
                nonce.as_deref(),
                tag.as_deref(),
                aad.as_deref(),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Genpass {
            length,
            no_upper,
            no_lower,
            no_digit,
            symbols,
        } => ops::password::genpass(*length, *no_upper, *no_lower, *no_digit, *symbols)
            .map_err(|e| anyhow::anyhow!("{}", e)),
        strx::cli::Commands::Uuid { ver } => {
            ops::password::generate_uuid(ver).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Ulid => {
            ops::password::generate_ulid().map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Nanoid { size } => {
            ops::password::generate_nanoid(*size).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Len {
            bytes,
            chars,
            graphemes,
        } => {
            ops::info::len(input, *bytes, *chars, *graphemes).map_err(|e| anyhow::anyhow!("{}", e))
        }
        strx::cli::Commands::Width => ops::info::width(input).map_err(|e| anyhow::anyhow!("{}", e)),
        strx::cli::Commands::Count { what } => {
            ops::info::count(input, what).map_err(|e| anyhow::anyhow!("{}", e))
        }
        #[cfg(feature = "jwt")]
        strx::cli::Commands::Jwt {
            secret,
            algorithm,
            format,
        } => {
            let fmt: ops::jwt::JwtOutputFormat = (*format).into();
            ops::jwt::decode_jwt(input, &fmt, secret.as_deref(), algorithm.as_deref())
                .map_err(|e| anyhow::anyhow!("{}", e))
        }
    }
}
