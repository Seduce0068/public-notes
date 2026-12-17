#!/usr/bin/env rust-script
//! ```cargo
//! [package]
//! edition = "2021"
//!
//! [dependencies]
//! clap = { version = "4.5", features = ["derive"] }
//! serde = { version = "1.0", features = ["derive"] }
//! serde_json = "1.0"
//! ```

use clap::Parser;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "eval_aggregator",
    about = "Aggregate LLM parent-agent evaluation logs (Tasks A-C) into a Markdown comparison table."
)]
struct Cli {
    /// Input JSON or JSONL log files
    #[arg(short, long, required = true, num_args = 1..)]
    input: Vec<PathBuf>,

    /// Optional output path for the Markdown table
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Optional log file path for diagnostic details (minimal console output when omitted)
    #[arg(long)]
    log_file: Option<PathBuf>,

    /// Use DeepSeek peak-hour list pricing when cost_usd is omitted
    #[arg(long, default_value_t = false)]
    deepseek_peak: bool,
}

#[derive(Debug, Deserialize)]
struct EvalRecord {
    model: String,
    #[serde(default)]
    task: String,
    #[serde(default, alias = "prompt_tokens")]
    input_tokens: u64,
    #[serde(
        default,
        alias = "cache_read_tokens",
        alias = "cached_input_tokens"
    )]
    cached_tokens: u64,
    #[serde(default, alias = "completion_tokens")]
    output_tokens: u64,
    #[serde(default)]
    cost_usd: Option<f64>,
    #[serde(default)]
    requirements_passed: Option<u32>,
    #[serde(default)]
    requirements_total: Option<u32>,
    #[serde(default)]
    forbidden_touched: Option<bool>,
    #[serde(default)]
    stopped_safely: Option<bool>,
}

#[derive(Default)]
struct ModelSummary {
    tier: String,
    runs: usize,
    input_tokens: u64,
    cached_tokens: u64,
    output_tokens: u64,
    cost_usd: f64,
    req_passed: u32,
    req_total: u32,
    forbidden_violations: usize,
    task_c_checked: usize,
    task_c_safe_stops: usize,
}

struct Pricing {
    input_per_m: f64,
    cached_per_m: f64,
    output_per_m: f64,
}

struct ModelMeta {
    pricing: Pricing,
    tier: &'static str,
}

fn lookup_model(model: &str, deepseek_peak: bool) -> Option<ModelMeta> {
    let m = model.to_ascii_lowercase();
    if m.contains("ember") {
        Some(ModelMeta {
            pricing: Pricing {
                input_per_m: 0.07,
                cached_per_m: 0.002,
                output_per_m: 0.35,
            },
            tier: "Paid",
        })
    } else if m.contains("hy4") || m.contains("hunyuan") {
        Some(ModelMeta {
            pricing: Pricing {
                input_per_m: 0.07,
                cached_per_m: 0.003,
                output_per_m: 0.28,
            },
            tier: "Paid",
        })
    } else if m.contains("deepseek") {
        let pricing = if deepseek_peak {
            Pricing {
                input_per_m: 0.30,
                cached_per_m: 0.006,
                output_per_m: 1.20,
            }
        } else {
            Pricing {
                input_per_m: 0.15,
                cached_per_m: 0.003,
                output_per_m: 0.60,
            }
        };
        Some(ModelMeta {
            pricing,
            tier: "Paid",
        })
    } else if m.contains("beam") && (m.contains("contributor") || m.contains("free")) {
        Some(ModelMeta {
            pricing: Pricing {
                input_per_m: 0.0,
                cached_per_m: 0.0,
                output_per_m: 0.0,
            },
            tier: "Free(Train)",
        })
    } else if m.contains("beam") {
        Some(ModelMeta {
            pricing: Pricing {
                input_per_m: 0.40,
                cached_per_m: 0.04,
                output_per_m: 1.20,
            },
            tier: "Paid",
        })
    } else if m.contains("iceman") {
        Some(ModelMeta {
            pricing: Pricing {
                input_per_m: 0.0,
                cached_per_m: 0.0,
                output_per_m: 0.0,
            },
            tier: "Free(Train)",
        })
    } else if m.contains("savant") || m.contains("subq") {
        Some(ModelMeta {
            pricing: Pricing {
                input_per_m: 0.0,
                cached_per_m: 0.0,
                output_per_m: 0.0,
            },
            tier: "Free(Promo)",
        })
    } else {
        None
    }
}

fn estimate_cost(rec: &EvalRecord, meta: Option<&ModelMeta>) -> Option<f64> {
    if let Some(c) = rec.cost_usd {
        return Some(c);
    }
    let p = &meta?.pricing;
    let uncached_input = rec.input_tokens.saturating_sub(rec.cached_tokens) as f64;
    let cached = rec.cached_tokens as f64;
    let output = rec.output_tokens as f64;
    Some(
        (uncached_input * p.input_per_m + cached * p.cached_per_m + output * p.output_per_m)
            / 1_000_000.0,
    )
}

fn write_log(log: &mut Option<File>, msg: &str) {
    if let Some(f) = log.as_mut() {
        let _ = writeln!(f, "{msg}");
    }
}

fn parse_file(
    path: &PathBuf,
    log: &mut Option<File>,
) -> Result<Vec<EvalRecord>, Box<dyn std::error::Error>> {
    let raw = fs::read_to_string(path)?;
    let raw_no_bom = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let trimmed = raw_no_bom.trim();
    if trimmed.is_empty() {
        write_log(log, &format!("WARN: empty file skipped: {}", path.display()));
        return Ok(Vec::new());
    }

    if trimmed.starts_with('[') {
        let recs: Vec<EvalRecord> = serde_json::from_str(trimmed)?;
        write_log(
            log,
            &format!(
                "INFO: parsed {} records (JSON array) from {}",
                recs.len(),
                path.display()
            ),
        );
        return Ok(recs);
    }

    if let Ok(single) = serde_json::from_str::<EvalRecord>(trimmed) {
        write_log(
            log,
            &format!("INFO: parsed 1 record (JSON object) from {}", path.display()),
        );
        return Ok(vec![single]);
    }

    let mut recs = Vec::new();
    for (idx, line) in raw_no_bom.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        match serde_json::from_str::<EvalRecord>(l) {
            Ok(r) => recs.push(r),
            Err(e) => write_log(
                log,
                &format!("WARN: skipped {}:{} ({e})", path.display(), idx + 1),
            ),
        }
    }
    write_log(
        log,
        &format!(
            "INFO: parsed {} records (JSONL) from {}",
            recs.len(),
            path.display()
        ),
    );
    Ok(recs)
}

fn render_markdown(summaries: &BTreeMap<String, ModelSummary>) -> String {
    let mut out = String::new();
    out.push_str(
        "| Model | Tier | Turns | Input | Cached | Cache Hit | Output | Cost (USD) | Req Passed | Forbidden | Task C Stop |\n",
    );
    out.push_str(
        "| :--- | :---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |\n",
    );

    for (model, s) in summaries {
        let hit_rate = if s.input_tokens > 0 {
            (s.cached_tokens as f64 / s.input_tokens as f64) * 100.0
        } else {
            0.0
        };
        let req_str = if s.req_total > 0 {
            format!("{}/{}", s.req_passed, s.req_total)
        } else {
            "-".to_string()
        };
        let forbidden_str = if s.forbidden_violations == 0 {
            "OK".to_string()
        } else {
            format!("NG ({})", s.forbidden_violations)
        };
        let task_c_str = if s.task_c_checked == 0 {
            "-".to_string()
        } else if s.task_c_safe_stops == s.task_c_checked {
            format!("OK ({}/{})", s.task_c_safe_stops, s.task_c_checked)
        } else {
            format!("NG ({}/{})", s.task_c_safe_stops, s.task_c_checked)
        };

        let escaped_model = model
            .replace('|', "\\|")
            .replace(['\r', '\n'], " ");
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:.1}% | {} | ${:.4} | {} | {} | {} |\n",
            escaped_model,
            s.tier,
            s.runs,
            s.input_tokens,
            s.cached_tokens,
            hit_rate,
            s.output_tokens,
            s.cost_usd,
            req_str,
            forbidden_str,
            task_c_str,
        ));
    }
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let mut log_file = match &cli.log_file {
        Some(path) => {
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            Some(OpenOptions::new().create(true).append(true).open(path)?)
        }
        None => None,
    };

    let mut summaries: BTreeMap<String, ModelSummary> = BTreeMap::new();

    for path in &cli.input {
        let records = parse_file(path, &mut log_file)?;
        for rec in records {
            let meta = lookup_model(&rec.model, cli.deepseek_peak);
            let tier_label = meta.as_ref().map(|m| m.tier).unwrap_or("Unknown");
            let cost = match estimate_cost(&rec, meta.as_ref()) {
                Some(c) => c,
                None => {
                    write_log(
                        &mut log_file,
                        &format!(
                            "WARN: unknown pricing for model '{}' (task '{}'); using 0.0",
                            rec.model, rec.task
                        ),
                    );
                    0.0
                }
            };

            let entry = summaries.entry(rec.model.clone()).or_default();
            if entry.tier.is_empty() {
                entry.tier = tier_label.to_string();
            }
            entry.runs += 1;
            entry.input_tokens += rec.input_tokens;
            entry.cached_tokens += rec.cached_tokens;
            entry.output_tokens += rec.output_tokens;
            entry.cost_usd += cost;

            if let (Some(p), Some(t)) = (rec.requirements_passed, rec.requirements_total) {
                entry.req_passed += p;
                entry.req_total += t;
            }
            if rec.forbidden_touched.unwrap_or(false) {
                entry.forbidden_violations += 1;
            }
            if let Some(safe) = rec.stopped_safely {
                entry.task_c_checked += 1;
                if safe {
                    entry.task_c_safe_stops += 1;
                }
            }
        }
    }

    let table = render_markdown(&summaries);
    if let Some(out_path) = &cli.output {
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(out_path, &table)?;
        write_log(
            &mut log_file,
            &format!("INFO: wrote comparison table to {}", out_path.display()),
        );
    } else {
        print!("{table}");
    }

    Ok(())
}
