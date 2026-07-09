use std::{fs, fs::File, io::Write};

use chrono::Local;
use clap::CommandFactory;
use zellij_mcp_server::{interactive::ReplCommand, mcp::tools};

const BOOK_SRC_DIR: &str = "docs/book/src";

fn localize_clap_help(help: String) -> String {
    help.replace("Usage:", "用法:")
        .replace("Commands:", "命令:")
        .replace("Arguments:", "参数:")
        .replace("Options:", "选项:")
        .replace(
            "Print this message or the help of the given subcommand(s)",
            "显示帮助信息",
        )
        .replace("Print help", "显示帮助")
        .replace("Print version", "显示版本")
}

fn render_subcmd_docs(doc: &mut String, command: &mut clap::Command, prefix: &str, depth: usize) {
    let name = command.get_name().to_string();
    if name == "help" {
        return;
    }

    let full_path = if prefix.is_empty() {
        name.clone()
    } else {
        format!("{} {}", prefix, name)
    };

    let heading = "#".repeat(depth);
    doc.push_str(&format!("{} {}\n\n", heading, full_path));
    doc.push_str(&format!("```text\n>>> {} --help\n", full_path));
    doc.push_str(&localize_clap_help(command.render_long_help().to_string()));
    doc.push_str("```\n\n");

    for subcommand in command.get_subcommands_mut() {
        render_subcmd_docs(doc, subcommand, &full_path, depth + 1);
    }
}

fn gen_cli_docs() -> std::io::Result<()> {
    let mut repl_command = ReplCommand::command().override_usage("<COMMAND>");
    let mut doc = String::new();

    let current_date = Local::now().format("%Y-%m-%d").to_string();
    doc.push_str(" - 由 [gen_docs.rs](../../../../src/bin/gen_docs.rs) 生成，请勿手动编辑。\n");
    doc.push_str(&format!(" - 生成日期：{}\n\n", current_date));

    doc.push_str("# 交互式 CLI 命令\n\n");

    doc.push_str("```text\n>>> help\n");
    doc.push_str(&localize_clap_help(repl_command.render_help().to_string()));
    doc.push_str("```\n\n");

    for subcommand in repl_command.get_subcommands_mut() {
        render_subcmd_docs(&mut doc, subcommand, "", 2);
    }

    fs::create_dir_all(format!("{BOOK_SRC_DIR}/reference"))?;
    let mut file = File::create(format!("{BOOK_SRC_DIR}/reference/cli-command.md"))?;
    file.write_all(doc.as_bytes())?;
    Ok(())
}

fn extract_type(schema: &serde_json::Value) -> String {
    if let Some(any_of) = schema.get("anyOf").and_then(|value| value.as_array()) {
        let non_null: Vec<String> = any_of
            .iter()
            .filter(|schema| schema.get("type").and_then(|value| value.as_str()) != Some("null"))
            .map(extract_type)
            .collect();

        return if non_null.len() == 1 {
            format!("{}?", non_null[0])
        } else {
            non_null.join(" | ")
        };
    }

    if schema.get("type").and_then(|value| value.as_str()) == Some("array") {
        let item_type = schema
            .get("items")
            .map(extract_type)
            .unwrap_or_else(|| "any".to_string());
        return format!("{}[]", item_type);
    }

    if let Some(type_array) = schema.get("type").and_then(|value| value.as_array()) {
        let non_null: Vec<&str> = type_array
            .iter()
            .filter_map(|value| value.as_str())
            .filter(|value| *value != "null")
            .collect();

        return if non_null.len() == 1 {
            format!("{}?", non_null[0])
        } else {
            non_null.join(" | ")
        };
    }

    schema
        .get("type")
        .and_then(|value| value.as_str())
        .unwrap_or("any")
        .to_string()
}

fn gen_mcp_docs() -> std::io::Result<()> {
    let mut doc = String::new();
    let tool_router = tools::session::tool_router()
        + tools::tab::tool_router()
        + tools::pane::tool_router()
        + tools::readwrite::tool_router();
    let mut mcp_tools = tool_router.list_all();
    mcp_tools.sort_by(|left, right| left.name.cmp(&right.name));

    let current_date = Local::now().format("%Y-%m-%d").to_string();
    doc.push_str(" - 由 [gen_docs.rs](../../../../src/bin/gen_docs.rs) 生成，请勿手动编辑。\n");
    doc.push_str(&format!(" - 生成日期：{}\n\n", current_date));

    doc.push_str("# MCP 工具\n\n");

    for tool in mcp_tools {
        doc.push_str(&format!("## {}\n\n", tool.name));
        if let Some(description) = &tool.description {
            doc.push_str(&format!("{}\n\n", description));
        }

        if let Some(properties) = tool
            .input_schema
            .get("properties")
            .and_then(|properties| properties.as_object())
        {
            if properties.is_empty() {
                continue;
            }

            let required: Vec<&str> = tool
                .input_schema
                .get("required")
                .and_then(|required| required.as_array())
                .map(|array| array.iter().filter_map(|value| value.as_str()).collect())
                .unwrap_or_default();

            doc.push_str("**参数：**\n\n");
            for (parameter, schema) in properties {
                let type_name = extract_type(schema);
                let description = schema
                    .get("description")
                    .and_then(|description| description.as_str())
                    .unwrap_or("");
                let required_label = if required.contains(&parameter.as_str()) {
                    "*(必填)*"
                } else {
                    "*(可选)*"
                };
                doc.push_str(&format!(
                    "- **`{}`** `{}` {}\n\n",
                    parameter, type_name, required_label
                ));
                for line in description.lines() {
                    if line.trim().is_empty() {
                        doc.push('\n');
                    } else {
                        doc.push_str(&format!("  {}\n", line));
                    }
                }
                doc.push('\n');
            }
            doc.push('\n');
        }
    }

    fs::create_dir_all(format!("{BOOK_SRC_DIR}/reference"))?;
    let mut file = File::create(format!("{BOOK_SRC_DIR}/reference/mcp-command.md"))?;
    file.write_all(doc.as_bytes())?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    gen_cli_docs()?;
    gen_mcp_docs()
}
