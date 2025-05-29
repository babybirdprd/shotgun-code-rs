use crate::error::{CommandError, Result}; // Assuming CommandError is defined
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
  static ref FILE_DIFF_START_REGEX: Regex =
    Regex::new(r"(?m)^diff --git ").expect("Invalid regex FILE_DIFF_START_REGEX");
  static ref HUNK_HEADER_REGEX: Regex =
    Regex::new(r"^@@ .* @@").expect("Invalid regex HUNK_HEADER_REGEX");
}

pub fn split_shotgun_diff(git_diff_text: String, approx_line_limit: usize) -> Result<Vec<String>> {
  if git_diff_text.trim().is_empty() {
    return Ok(Vec::new());
  }
  if approx_line_limit == 0 {
    // If limit is 0, don't split, return as one block
    return Ok(vec![git_diff_text.trim().to_string()]);
  }

  let start_indices: Vec<_> = FILE_DIFF_START_REGEX
    .find_iter(&git_diff_text)
    .map(|m| m.start())
    .collect();

  let mut file_diff_blocks: Vec<String> = Vec::new();

  if start_indices.is_empty() {
    if !git_diff_text.trim().is_empty() {
      log::warn!(
        "SplitShotgunDiff: No 'diff --git' blocks found. Treating whole input as one block."
      );
      file_diff_blocks.push(git_diff_text);
    }
  } else {
    for i in 0..start_indices.len() {
      let start = start_indices[i];
      let end = if i + 1 < start_indices.len() {
        start_indices[i + 1]
      } else {
        git_diff_text.len()
      };
      let block = git_diff_text[start..end].trim().to_string();
      if !block.is_empty() {
        file_diff_blocks.push(block);
      }
    }
  }

  let mut split_diffs_intermediate: Vec<String> = Vec::new();
  let mut current_split_content = String::new();
  let mut current_split_lines_count = 0;

  for file_block in file_diff_blocks {
    if file_block.is_empty() {
      continue;
    }

    let file_block_lines_vec: Vec<&str> = file_block.lines().collect();
    let num_lines_in_file_block = file_block_lines_vec.len();

    if num_lines_in_file_block > approx_line_limit {
      // File block itself is too large, split by hunks
      if !current_split_content.is_empty() {
        split_diffs_intermediate.push(current_split_content.trim_end().to_string());
        current_split_content.clear();
        current_split_lines_count = 0;
      }

      let first_hunk_line_idx = file_block_lines_vec
        .iter()
        .position(|&line| HUNK_HEADER_REGEX.is_match(line));

      if first_hunk_line_idx.is_none() {
        log::warn!("Large file block without hunks. Adding as a single (large) split.");
        split_diffs_intermediate.push(file_block + "\n"); // Add newline for consistency
        continue;
      }
      let first_hunk_idx = first_hunk_line_idx.unwrap();

      let file_header = file_block_lines_vec[..first_hunk_idx].join("\n") + "\n";
      let num_lines_in_header = first_hunk_idx;

      let mut current_file_split_hunks_content = String::new();
      let mut current_file_split_hunk_lines_count = 0;
      let mut hunk_start_idx_in_file_block = first_hunk_idx;

      while hunk_start_idx_in_file_block < num_lines_in_file_block {
        let mut hunk_end_idx_in_file_block = hunk_start_idx_in_file_block + 1;
        while hunk_end_idx_in_file_block < num_lines_in_file_block
          && !HUNK_HEADER_REGEX.is_match(file_block_lines_vec[hunk_end_idx_in_file_block])
        {
          hunk_end_idx_in_file_block += 1;
        }

        let current_hunk_str =
          file_block_lines_vec[hunk_start_idx_in_file_block..hunk_end_idx_in_file_block].join("\n");
        let num_lines_in_current_hunk = hunk_end_idx_in_file_block - hunk_start_idx_in_file_block;

        // If this single hunk (plus header) is larger than limit, it gets its own split
        if num_lines_in_header + num_lines_in_current_hunk > approx_line_limit
          && current_file_split_hunk_lines_count == 0
        {
          split_diffs_intermediate.push(format!("{}{}\n", file_header, current_hunk_str));
          hunk_start_idx_in_file_block = hunk_end_idx_in_file_block;
          continue;
        }

        // If adding this hunk exceeds the limit (for this file's partial split)
        if current_file_split_hunk_lines_count > 0
          && (num_lines_in_header + current_file_split_hunk_lines_count + num_lines_in_current_hunk
            > approx_line_limit)
        {
          split_diffs_intermediate.push(format!(
            "{}{}",
            file_header, current_file_split_hunks_content
          ));
          current_file_split_hunks_content.clear();
          current_file_split_hunk_lines_count = 0;
        }

        current_file_split_hunks_content.push_str(&current_hunk_str);
        current_file_split_hunks_content.push('\n');
        current_file_split_hunk_lines_count += num_lines_in_current_hunk;
        hunk_start_idx_in_file_block = hunk_end_idx_in_file_block;
      }

      if !current_file_split_hunks_content.is_empty() {
        split_diffs_intermediate.push(format!(
          "{}{}",
          file_header,
          current_file_split_hunks_content.trim_end()
        ));
      }
    } else {
      // File block is not too large by itself
      if current_split_lines_count > 0
        && (current_split_lines_count + num_lines_in_file_block > approx_line_limit)
      {
        split_diffs_intermediate.push(current_split_content.trim_end().to_string());
        current_split_content.clear();
        current_split_lines_count = 0;
      }
      current_split_content.push_str(&file_block);
      current_split_content.push('\n'); // Add newline between file blocks
      current_split_lines_count += num_lines_in_file_block;
    }
  }

  if !current_split_content.is_empty() {
    split_diffs_intermediate.push(current_split_content.trim_end().to_string());
  }

  let final_splits: Vec<String> = split_diffs_intermediate
    .into_iter()
    .map(|s| s.trim().to_string())
    .filter(|s| !s.is_empty())
    .collect();

  if approx_line_limit > 0 && final_splits.len() > 1 {
    return Ok(merge_small_splits_heuristic(
      final_splits,
      approx_line_limit,
    ));
  }

  Ok(final_splits)
}

fn merge_small_splits_heuristic(
  initial_splits: Vec<String>,
  approx_line_limit: usize,
) -> Vec<String> {
  if initial_splits.len() <= 1 {
    return initial_splits;
  }

  let max_allowed_lines = (approx_line_limit as f64 * 1.25) as usize; // Allow merging up to 25% over limit
  log::debug!(
    "Merge heuristic: Max allowed lines per merged split: {}",
    max_allowed_lines
  );

  let mut merged_splits: Vec<String> = Vec::new();
  let mut current_merge_candidate = String::new();
  let mut current_candidate_lines = 0;

  for split_content in initial_splits {
    let split_lines = split_content.lines().count();

    if current_candidate_lines == 0 {
      current_merge_candidate = split_content;
      current_candidate_lines = split_lines;
    } else {
      // +1 for the newline separator between diffs
      if current_candidate_lines + 1 + split_lines <= max_allowed_lines {
        current_merge_candidate.push('\n');
        current_merge_candidate.push_str(&split_content);
        current_candidate_lines += 1 + split_lines;
      } else {
        merged_splits.push(current_merge_candidate);
        current_merge_candidate = split_content;
        current_candidate_lines = split_lines;
      }
    }
  }

  if !current_merge_candidate.is_empty() {
    merged_splits.push(current_merge_candidate);
  }

  log::info!(
    "Merge heuristic: Merged into {} final splits.",
    merged_splits.len()
  );
  merged_splits
}
