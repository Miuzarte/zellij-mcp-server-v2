use std::{collections::BTreeSet, fs, path::PathBuf, time::Duration};

use anyhow::Context;
use chrono::Local;
use zellij_utils::data::{BareKey, KeyModifier};

use super::ZellijSessionManager;
use crate::{manager::ActionReplyMode, zellij_ipc};

/// 显示屏幕输出的范围
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DumpRange {
    /// 显示最后 n 行
    Last(usize),
    /// 显示开始到结尾的若干行
    Range { start: usize, end: usize },
    /// 显示整个屏幕
    Viewport(bool),
}

fn process_escape_sequences(input: &str) -> String {
    let mut result = String::new();
    let mut chars = input.chars();

    while let Some(character) = chars.next() {
        if character != '\\' {
            result.push(character);
            continue;
        }

        let Some(next) = chars.next() else {
            result.push('\\');
            continue;
        };

        match next {
            'r' => result.push('\r'),
            'n' => result.push('\n'),
            't' => result.push('\t'),
            '0' => result.push('\0'),
            'e' => result.push('\x1B'),
            '\\' => result.push('\\'),
            'x' => {
                let hex: String = chars.by_ref().take(2).collect();
                match u8::from_str_radix(&hex, 16) {
                    Ok(byte) => result.push(byte as char),
                    Err(_) => {
                        result.push('\\');
                        result.push('x');
                        result.push_str(&hex);
                    }
                }
            }
            _ => {
                result.push('\\');
                result.push(next);
            }
        }
    }

    result
}

fn parse_key_string(key: &str) -> anyhow::Result<(BareKey, BTreeSet<KeyModifier>)> {
    let mut modifiers = BTreeSet::new();
    let key = key.to_lowercase();

    if let Some(base) = key.strip_prefix("ctrl+").or_else(|| key.strip_prefix('^')) {
        modifiers.insert(KeyModifier::Ctrl);
        let key = match base {
            "c" => BareKey::Char('c'),
            "d" => BareKey::Char('d'),
            "z" => BareKey::Char('z'),
            "l" => BareKey::Char('l'),
            _ => anyhow::bail!("Unknown ctrl key: {}", base),
        };

        return Ok((key, modifiers));
    }

    if let Some(base) = key.strip_prefix("alt+") {
        modifiers.insert(KeyModifier::Alt);
        let Some(character) = base.chars().next() else {
            anyhow::bail!("Alt key must include a character");
        };

        return Ok((BareKey::Char(character), modifiers));
    }

    let key = match key.as_str() {
        "enter" | "return" => BareKey::Enter,
        "tab" => BareKey::Tab,
        "backspace" | "bs" => BareKey::Backspace,
        "esc" | "escape" => BareKey::Esc,
        "delete" | "del" => BareKey::Delete,
        "insert" | "ins" => BareKey::Insert,
        "home" => BareKey::Home,
        "end" => BareKey::End,
        "pageup" | "pgup" => BareKey::PageUp,
        "pagedown" | "pgdn" => BareKey::PageDown,
        "up" => BareKey::Up,
        "down" => BareKey::Down,
        "left" => BareKey::Left,
        "right" => BareKey::Right,
        value if value.starts_with('f') && value.len() > 1 => {
            let number = value
                .get(1..)
                .context("Invalid function key")?
                .parse::<u8>()
                .with_context(|| format!("Invalid function key: {}", value))?;
            BareKey::F(number)
        }
        value if value.chars().count() == 1 => {
            let Some(character) = value.chars().next() else {
                anyhow::bail!("Unknown key: {}", key);
            };
            BareKey::Char(character)
        }
        _ => anyhow::bail!("Unknown key: {}", key),
    };

    Ok((key, modifiers))
}

fn format_key_name(key: &BareKey, modifiers: &BTreeSet<KeyModifier>) -> String {
    let mut parts = Vec::new();

    for modifier in modifiers {
        parts.push(match modifier {
            KeyModifier::Ctrl => "Ctrl",
            KeyModifier::Alt => "Alt",
            KeyModifier::Shift => "Shift",
            KeyModifier::Super => "Super",
        });
    }

    let key = match key {
        BareKey::Char(character) => character.to_string(),
        BareKey::Enter => "Enter".to_string(),
        BareKey::Tab => "Tab".to_string(),
        BareKey::Backspace => "Backspace".to_string(),
        BareKey::Esc => "Esc".to_string(),
        BareKey::Delete => "Delete".to_string(),
        BareKey::Insert => "Insert".to_string(),
        BareKey::Home => "Home".to_string(),
        BareKey::End => "End".to_string(),
        BareKey::PageUp => "PageUp".to_string(),
        BareKey::PageDown => "PageDown".to_string(),
        BareKey::Up => "Up".to_string(),
        BareKey::Down => "Down".to_string(),
        BareKey::Left => "Left".to_string(),
        BareKey::Right => "Right".to_string(),
        BareKey::F(number) => format!("F{}", number),
        _ => format!("{:?}", key),
    };

    if parts.is_empty() {
        key
    } else {
        format!("{}+{}", parts.join("+"), key)
    }
}

fn key_to_bytes(key: &BareKey, modifiers: &BTreeSet<KeyModifier>) -> anyhow::Result<Vec<u8>> {
    if modifiers.contains(&KeyModifier::Ctrl)
        && let BareKey::Char(character) = key
    {
        let byte = (character.to_ascii_uppercase() as u8) & 0x1F;
        return Ok(vec![byte]);
    }

    let mut bytes = match key {
        BareKey::Enter => vec![0x0D],
        BareKey::Tab => vec![0x09],
        BareKey::Backspace => vec![0x08],
        BareKey::Esc => vec![0x1B],
        BareKey::Delete => vec![0x1B, 0x5B, 0x33, 0x7E],
        BareKey::Insert => vec![0x1B, 0x5B, 0x32, 0x7E],
        BareKey::Home => vec![0x1B, 0x5B, 0x48],
        BareKey::End => vec![0x1B, 0x5B, 0x46],
        BareKey::PageUp => vec![0x1B, 0x5B, 0x35, 0x7E],
        BareKey::PageDown => vec![0x1B, 0x5B, 0x36, 0x7E],
        BareKey::Up => vec![0x1B, 0x5B, 0x41],
        BareKey::Down => vec![0x1B, 0x5B, 0x42],
        BareKey::Right => vec![0x1B, 0x5B, 0x43],
        BareKey::Left => vec![0x1B, 0x5B, 0x44],
        BareKey::F(number) => match number {
            1 => vec![0x1B, 0x4F, 0x50],
            2 => vec![0x1B, 0x4F, 0x51],
            3 => vec![0x1B, 0x4F, 0x52],
            4 => vec![0x1B, 0x4F, 0x53],
            5..=12 => {
                let code = match number {
                    5 => 0x31,
                    6 => 0x37,
                    7 => 0x38,
                    8 => 0x39,
                    9 => 0x30,
                    10 => 0x31,
                    11 => 0x33,
                    12 => 0x34,
                    _ => unreachable!("number is restricted to 5..=12"),
                };
                vec![0x1B, 0x5B, 0x31, code, 0x7E]
            }
            _ => anyhow::bail!("Unsupported function key: F{}", number),
        },
        BareKey::Char(character) => character.to_string().into_bytes(),
        _ => anyhow::bail!("Unsupported key: {:?}", key),
    };

    if modifiers.contains(&KeyModifier::Alt) {
        bytes.insert(0, 0x1B);
    }

    Ok(bytes)
}

/// 实现输入输出函数
impl ZellijSessionManager {
    pub fn write_text(&mut self, text: &str, add_newline: bool) -> anyhow::Result<String> {
        let text = process_escape_sequences(text);
        let content = if add_newline {
            format!("{}\n", text)
        } else {
            text
        };

        self.write_to_pane(content)?;
        std::thread::sleep(Duration::from_millis(100));

        match self.dump_for_write() {
            Ok(content) => Ok(content),
            Err(error) => {
                tracing::debug!("Failed to dump screen after write: {}", error);
                Ok("[-] Failed to dump screen".to_string())
            }
        }
    }

    pub fn write_multiple(&mut self, texts: &[String]) -> anyhow::Result<String> {
        for text in texts {
            let text = process_escape_sequences(text);
            self.write_to_pane(format!("{}\n", text))?;
            std::thread::sleep(Duration::from_millis(50));
        }

        std::thread::sleep(Duration::from_millis(100));

        match self.dump_for_write() {
            Ok(content) => Ok(content),
            Err(error) => {
                tracing::debug!("Failed to dump screen after write: {}", error);
                Ok("[-] Failed to dump screen".to_string())
            }
        }
    }

    pub fn send_key_string(&self, key: &str) -> anyhow::Result<String> {
        let (key, modifiers) = parse_key_string(key)?;
        let key_name = format_key_name(&key, &modifiers);

        self.send_key(key, modifiers)?;

        tracing::debug!("Sent key to pane: {}", key_name);

        Ok(key_name)
    }

    fn write_to_pane(&self, text: String) -> anyhow::Result<()> {
        let action = vec![zellij_ipc::write_chars_action(text.clone())];
        if self.has_active_ui_clients() {
            self.send_action(action, ActionReplyMode::UnblockOrLog, None)?;
        } else {
            self.send_action_as_ui_client(
                action,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )?;
        }

        tracing::debug!("Wrote to pane: {:?}", text);

        Ok(())
    }

    fn send_bytes(&self, bytes: Vec<u8>) -> anyhow::Result<()> {
        let action = vec![zellij_ipc::write_action(bytes.clone())];
        if self.has_active_ui_clients() {
            self.send_action(action, ActionReplyMode::UnblockOrLog, None)?;
        } else {
            self.send_action_as_ui_client(
                action,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )?;
        }

        tracing::debug!("Sent bytes to pane: {:?}", bytes);

        Ok(())
    }

    fn send_key(&self, key: BareKey, modifiers: BTreeSet<KeyModifier>) -> anyhow::Result<()> {
        let bytes = key_to_bytes(&key, &modifiers)?;
        self.send_bytes(bytes)?;
        Ok(())
    }

    pub fn dump_screen(&self, range: DumpRange) -> anyhow::Result<(String, Option<PathBuf>)> {
        let include_scrollback = match range {
            DumpRange::Viewport(include_scrollback) => include_scrollback,
            DumpRange::Last(_) | DumpRange::Range { .. } => true,
        };
        let (lines, path) = self.dump_screen_lines(include_scrollback)?;

        let selected_lines = match range {
            DumpRange::Last(last) => {
                if last == 0 {
                    anyhow::bail!("last must be greater than 0");
                }

                lines.into_iter().rev().take(last).rev().collect::<Vec<_>>()
            }
            DumpRange::Range { start, end } => {
                if start == 0 {
                    anyhow::bail!("start must be greater than 0");
                }

                if end < start {
                    anyhow::bail!("end must be greater than or equal to start");
                }

                lines
                    .into_iter()
                    .skip(start.saturating_sub(1))
                    .take(end - start + 1)
                    .collect::<Vec<_>>()
            }
            DumpRange::Viewport(_) => lines,
        };

        Ok((selected_lines.join("\n"), path))
    }

    fn dump_screen_lines(
        &self,
        include_scrollback: bool,
    ) -> anyhow::Result<(Vec<String>, Option<PathBuf>)> {
        let err_context = || "Failed to dump screen";

        let (dump_file_path, do_remove) = match self.dump_screen_dir {
            Some(ref path) => {
                let current_time = Local::now().format("%Y-%m-%d-%H-%M-%S").to_string();
                (
                    PathBuf::from(path).join(format!("zellij-dump-{}.txt", current_time)),
                    false,
                )
            }
            None => (
                std::env::temp_dir().join(format!("zellij-dump-{}.txt", std::process::id())),
                true,
            ),
        };

        let dump_action = vec![zellij_ipc::dump_screen_action(
            Some(dump_file_path.clone()),
            include_scrollback,
            self.current_pane_id,
            false,
        )];
        if self.has_active_ui_clients() {
            self.send_action(dump_action, ActionReplyMode::UnblockOrLog, None)
                .with_context(err_context)?;
        } else {
            self.send_action_as_ui_client(
                dump_action,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )
            .with_context(err_context)?;
        }

        let content = fs::read_to_string(&dump_file_path)
            .with_context(|| format!("Failed to read temp file: {:?}", dump_file_path))?;

        let all_lines: Vec<&str> = content.lines().collect();
        let first_valid = all_lines.iter().position(|line| !line.trim().is_empty());
        let last_valid = all_lines.iter().rposition(|line| !line.trim().is_empty());

        let cleaned_lines = match (first_valid, last_valid) {
            (Some(start), Some(end)) => &all_lines[start..=end],
            _ => &[] as &[&str],
        };

        let cleaned_vec: Vec<String> = cleaned_lines.iter().map(|&line| line.to_string()).collect();

        if do_remove {
            if let Err(error) = fs::remove_file(&dump_file_path) {
                tracing::debug!(
                    "Failed to remove temporary dump file '{}': {}",
                    dump_file_path.display(),
                    error
                );
            }
            Ok((cleaned_vec, None))
        } else {
            Ok((cleaned_vec, Some(dump_file_path)))
        }
    }

    fn dump_for_write(&mut self) -> anyhow::Result<String> {
        let (lines, _) = self.dump_screen_lines(true)?;

        let mut new_start = 0;

        if let Some(ref old_lines) = self.last_dump_message {
            let match_end = old_lines.len().saturating_sub(1);

            let common = (0..std::cmp::min(match_end, lines.len()))
                .take_while(|&index| old_lines[index] == lines[index])
                .count();

            if common > 0 {
                new_start = common.saturating_sub(1);
            } else {
                let max_possible_overlap = std::cmp::min(match_end, lines.len());
                for index in (1..=max_possible_overlap).rev() {
                    if old_lines[match_end - index..match_end] == lines[..index] {
                        new_start = index.saturating_sub(1);
                        break;
                    }
                }
            }
        }

        let result_lines = &lines[new_start..];
        let start_index = result_lines.len().saturating_sub(20);
        let result = result_lines[start_index..].join("\n");

        self.last_dump_message = Some(lines);

        Ok(result)
    }
}
