use crate::entities::Translation;
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[napi]
#[derive(PartialEq, Debug, Serialize, Deserialize)]
pub enum DuplicationType {
  InterPackage,
  ModuleTranslation,
  ExternalProjects,
}

pub struct DuplicationReport<'a> {
  pub(crate) translation: &'a Translation,
  pub(crate) duplication_type: DuplicationType,
}

#[napi(object)]
pub struct AllOccurenceDuplicationReport {
  pub translations: Vec<Translation>,
  pub duplication_type: DuplicationType,
}

pub fn analyse_duplication<'a>(
  project_path: &str,
  modules_directories: &[String],
  translations_to_check: &[&'a Translation],
  all_translations: &HashMap<String, Vec<&Translation>>,
) -> Vec<DuplicationReport<'a>> {
  let mut duplications: Vec<DuplicationReport<'a>> = Vec::new();
  for translation in translations_to_check {
    let translations_found = match all_translations.get(&translation.value) {
      Some(translations) => translations,
      None => continue,
    };

    if translations_found.len() == 1 {
      continue;
    }

    if translations_found
      .iter()
      .find(|t| {
        modules_directories
          .iter()
          .find(|module_path| t.relative_path.contains(*module_path))
          .is_some()
      })
      .is_some()
    {
      duplications.push(DuplicationReport {
        translation,
        duplication_type: DuplicationType::ModuleTranslation,
      });
      continue;
    }

    if translations_found
      .iter()
      .filter(|t| t.relative_path.contains(project_path))
      .count()
      > 1
    {
      duplications.push(DuplicationReport {
        translation,
        duplication_type: DuplicationType::InterPackage,
      });
      continue;
    }

    duplications.push(DuplicationReport {
      translation,
      duplication_type: DuplicationType::ExternalProjects,
    });
  }

  duplications
}

pub fn print_global_duplication_report(duplications: &[DuplicationReport]) {
  let count_inter_duplication = duplications
    .iter()
    .filter(|duplication| duplication.duplication_type == DuplicationType::InterPackage)
    .count();
  let count_common_duplication = duplications
    .iter()
    .filter(|duplication| duplication.duplication_type == DuplicationType::ModuleTranslation)
    .count();
  let count_external_duplication = duplications
    .iter()
    .filter(|duplication| duplication.duplication_type == DuplicationType::ExternalProjects)
    .count();

  println!("Global duplication report :");
  println!("Inter-package duplication : {}", count_inter_duplication);
  println!(
    "Common-translation duplication : {}",
    count_common_duplication
  );
  println!(
    "External-projects duplication : {}",
    count_external_duplication
  );
  println!(
    "Total duplication : {}",
    count_inter_duplication + count_common_duplication + count_external_duplication
  );
}
