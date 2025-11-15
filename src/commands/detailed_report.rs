use crate::analyse_project_duplication::{analyse_duplication, AllOccurenceDuplicationReport};
use crate::get_translation_for_project::get_translations_for_project;
use crate::load_translations::{
  load_translations, load_translations_from_folder_path, Translation,
};
use crate::map_translations_by_key::map_translations_by_translation;
use crate::search_recursive_regex::search_recursive_regex;
use crate::settings::Settings;
use crate::utils::is_package_in_paths;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::borrow::Borrow;
use std::collections::HashSet;
use std::error::Error;
use std::path::Path;

/// Generate detailed report for a specific project
#[napi]
pub fn detailed_report_for_project(
  paths_to_compare: Vec<String>,
  package_path: String,
  config: Settings,
) -> Result<Vec<AllOccurenceDuplicationReport>> {
  let path_to_compare = paths_to_compare
    .iter()
    .map(|path| Path::new(path))
    .collect::<Vec<&Path>>();
  let translations = load_translations_from_folder_path(&path_to_compare, &config)
    .expect("Unable to load all translations files");

  let translations_indexed = map_translations_by_translation(&translations);

  let project_translations = if is_package_in_paths(paths_to_compare.as_slice(), &package_path) {
    translations
      .iter()
      .filter(|t| t.relative_path.contains(&package_path))
      .map(|t| t.to_owned())
      .collect()
  } else {
    load_translations_from_folder_path(&[Path::new(&package_path)], &config).unwrap()
  };

  let project_translations_ref = project_translations
    .iter()
    .map(|t| t.borrow())
    .collect::<Vec<&Translation>>();

  let reports_duplication = analyse_duplication(
    &package_path,
    &config.modules_directories.unwrap_or(vec![]),
    &project_translations_ref,
    &translations_indexed,
  );

  let mut displayed_translations: HashSet<String> = HashSet::new();
  let mut all_duplications_report = Vec::new();

  for duplication in reports_duplication {
    if !displayed_translations.insert(duplication.translation.value.clone()) {
      continue;
    }

    let other_usages = translations_indexed
      .get(&duplication.translation.value)
      .unwrap();

    all_duplications_report.push(AllOccurenceDuplicationReport {
      translations: other_usages
        .iter()
        .map(|t| t.to_owned().to_owned())
        .collect(),
      duplication_type: duplication.duplication_type,
    })
  }

  Ok(all_duplications_report)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_hashset_deduplication() {
    // Test HashSet behavior used in detailed_report_for_project
    let mut displayed: HashSet<String> = HashSet::new();

    // First insertion returns true
    assert!(displayed.insert("translation1".to_string()));

    // Duplicate insertion returns false
    assert!(!displayed.insert("translation1".to_string()));

    // Different value returns true
    assert!(displayed.insert("translation2".to_string()));
  }
}
