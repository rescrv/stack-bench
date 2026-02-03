use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::str::FromStr;

use claudius::{Anthropic, ContentBlock, MessageCreateParams, Model, TextBlock, ThinkingConfig};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
struct Args {
    input: String,
    output: String,
    model: String,
    max_tokens: u32,
    limit: Option<usize>,
    delay_ms: u64,
}

#[derive(Debug, Deserialize)]
struct Row {
    numbers: Vec<i64>,
    postfix: Vec<String>,
    prefix: Vec<String>,
}

#[derive(Debug, Serialize)]
struct OutputRow {
    index: usize,
    numbers: Vec<i64>,
    expected_postfix: String,
    expected_prefix: String,
    postfix_output: Option<String>,
    postfix_response: Option<claudius::Message>,
    postfix_normalized: Option<String>,
    postfix_match: Option<bool>,
    postfix_usage: Option<claudius::Usage>,
    postfix_error: Option<String>,
    prefix_output: Option<String>,
    prefix_response: Option<claudius::Message>,
    prefix_normalized: Option<String>,
    prefix_match: Option<bool>,
    prefix_usage: Option<claudius::Usage>,
    prefix_error: Option<String>,
}

fn usage(program: &str) -> String {
    format!(
        "Usage: {program} [--input FILE] [--output FILE] [--model NAME] [--max-tokens N] [--limit N] [--delay-ms N]\n\nDefaults:\n  --input stack-bench.jsonl\n  --output results.jsonl\n  PLAN.md\n  --model claude-sonnet-4-5\n  --max-tokens 256\n  --limit (all rows)\n  --delay-ms 0\n"
    )
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        input: "head.jsonl".to_string(),
        output: "results.jsonl".to_string(),
        model: "claude-haiku-4-5".to_string(),
        max_tokens: 2048,
        limit: None,
        delay_ms: 1_000,
    };

    let mut it = env::args();
    let program = it.next().unwrap_or_else(|| "stack-bench".to_string());

    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--help" | "-h" => return Err(usage(&program)),
            "--input" => args.input = it.next().ok_or("--input requires a value")?,
            "--output" => args.output = it.next().ok_or("--output requires a value")?,
            "--model" => args.model = it.next().ok_or("--model requires a value")?,
            "--max-tokens" => {
                args.max_tokens = it
                    .next()
                    .ok_or("--max-tokens requires a value")?
                    .parse::<u32>()
                    .map_err(|_| "--max-tokens must be an integer")?;
            }
            "--limit" => {
                args.limit = Some(
                    it.next()
                        .ok_or("--limit requires a value")?
                        .parse::<usize>()
                        .map_err(|_| "--limit must be an integer")?,
                );
            }
            "--delay-ms" => {
                args.delay_ms = it
                    .next()
                    .ok_or("--delay-ms requires a value")?
                    .parse::<u64>()
                    .map_err(|_| "--delay-ms must be an integer")?;
            }
            other => return Err(format!("unknown argument: {other}\n\n{}", usage(&program))),
        }
    }

    if args.max_tokens == 0 {
        return Err("--max-tokens must be > 0".to_string());
    }

    Ok(args)
}

fn extract_text(message: &claudius::Message) -> String {
    let mut output = String::new();
    for block in &message.content {
        if let ContentBlock::Text(TextBlock { text, .. }) = block {
            if !output.is_empty() {
                output.push('\n');
            }
            output.push_str(text);
        }
    }
    output
}

fn normalize_output(text: &str) -> String {
    let trimmed = text.trim();
    let stripped = if let Some(rest) = trimmed.strip_prefix("OUTPUT:") {
        rest
    } else {
        trimmed
    };
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tokens_to_expected(tokens: &[String]) -> String {
    tokens.join(" ")
}

fn numbers_csv(numbers: &[i64]) -> String {
    numbers
        .iter()
        .map(std::string::ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

async fn run_one(
    client: &Anthropic,
    model: &Model,
    max_tokens: u32,
    system: String,
    numbers: &[i64],
) -> Result<claudius::Message, String> {
    let mut params =
        MessageCreateParams::new(max_tokens, vec![numbers_csv(numbers).into()], model.clone());
    params.thinking = Some(ThinkingConfig::enabled(1024));
    params.system = Some(system.into());
    client.send(params).await.map_err(|e| e.to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = match parse_args() {
        Ok(args) => args,
        Err(msg) => {
            eprintln!("{msg}");
            if msg.starts_with("Usage:") {
                return Ok(());
            }
            return Err(msg.into());
        }
    };

    let model = Model::from_str(&args.model).map_err(|_| "invalid model")?;

    let client = Anthropic::new(None)?;

    let input = BufReader::new(File::open(&args.input)?);
    let mut output = BufWriter::new(File::create(&args.output)?);

    let mut seen = 0usize;
    let mut postfix_ok = 0usize;
    let mut prefix_ok = 0usize;
    let mut postfix_usage_total = claudius::Usage::new(0, 0);
    let mut prefix_usage_total = claudius::Usage::new(0, 0);

    for (index, line) in input.lines().enumerate() {
        if let Some(limit) = args.limit {
            if seen >= limit {
                break;
            }
        }

        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let row: Row = serde_json::from_str(&line)?;
        let expected_postfix = tokens_to_expected(&row.postfix);
        let expected_prefix = tokens_to_expected(&row.prefix);

        let postfix_prompt = include_str!("../postfix.md").to_string();
        let prefix_prompt = include_str!("../prefix.md").to_string();

        let postfix_result = run_one(
            &client,
            &model,
            args.max_tokens,
            postfix_prompt,
            &row.numbers,
        )
        .await;
        if args.delay_ms > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(args.delay_ms)).await;
        }
        let prefix_result = run_one(
            &client,
            &model,
            args.max_tokens,
            prefix_prompt,
            &row.numbers,
        )
        .await;

        let (
            postfix_output,
            postfix_response,
            postfix_normalized,
            postfix_match,
            postfix_usage,
            postfix_error,
        ) = match postfix_result {
            Ok(response) => {
                let text = extract_text(&response);
                let norm = normalize_output(&text);
                let is_match = norm == expected_postfix;
                let usage = response.usage;
                if is_match {
                    postfix_ok += 1;
                }
                postfix_usage_total = postfix_usage_total + usage;
                (
                    Some(text),
                    Some(response),
                    Some(norm),
                    Some(is_match),
                    Some(usage),
                    None,
                )
            }
            Err(err) => (None, None, None, None, None, Some(err)),
        };

        let (
            prefix_output,
            prefix_response,
            prefix_normalized,
            prefix_match,
            prefix_usage,
            prefix_error,
        ) = match prefix_result {
            Ok(response) => {
                let text = extract_text(&response);
                let norm = normalize_output(&text);
                let is_match = norm == expected_prefix;
                let usage = response.usage;
                if is_match {
                    prefix_ok += 1;
                }
                prefix_usage_total = prefix_usage_total + usage;
                (
                    Some(text),
                    Some(response),
                    Some(norm),
                    Some(is_match),
                    Some(usage),
                    None,
                )
            }
            Err(err) => (None, None, None, None, None, Some(err)),
        };

        let out = OutputRow {
            index,
            numbers: row.numbers,
            expected_postfix,
            expected_prefix,
            postfix_output,
            postfix_response,
            postfix_normalized,
            postfix_match,
            postfix_usage,
            postfix_error,
            prefix_output,
            prefix_response,
            prefix_normalized,
            prefix_match,
            prefix_usage,
            prefix_error,
        };

        serde_json::to_writer(&mut output, &out)?;
        output.write_all(b"\n")?;
        output.flush()?;

        seen += 1;
        let postfix_wrong = seen - postfix_ok;
        let prefix_wrong = seen - prefix_ok;

        eprintln!(
            "processed={} postfix_ok={} postfix_wrong={} prefix_ok={} prefix_wrong={} postfix_usage={{in:{},out:{}}} prefix_usage={{in:{},out:{}}}",
            seen,
            postfix_ok,
            postfix_wrong,
            prefix_ok,
            prefix_wrong,
            postfix_usage_total.input_tokens,
            postfix_usage_total.output_tokens,
            prefix_usage_total.input_tokens,
            prefix_usage_total.output_tokens
        );

        if args.delay_ms > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(args.delay_ms)).await;
        }
    }

    eprintln!(
        "done processed={} postfix_ok={} postfix_wrong={} prefix_ok={} prefix_wrong={} postfix_usage={{in:{},out:{}}} prefix_usage={{in:{},out:{}}} output={}",
        seen,
        postfix_ok,
        seen - postfix_ok,
        prefix_ok,
        seen - prefix_ok,
        postfix_usage_total.input_tokens,
        postfix_usage_total.output_tokens,
        prefix_usage_total.input_tokens,
        prefix_usage_total.output_tokens,
        args.output
    );

    Ok(())
}
