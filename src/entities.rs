use crate::analyse_project_duplication::DuplicationType;
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::str::FromStr;

fn serialize_path_lossy<S>(path: &PathBuf, serializer: S) -> Result<S::Ok, S::Error>
where
  S: serde::Serializer,
{
  serializer.serialize_str(&path.to_string_lossy())
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct Translation {
  pub relative_path: String,
  pub value: String,
  pub key: String,
}

#[napi]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageType {
  Apps,
  Modules,
}

impl FromStr for PackageType {
  type Err = String;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "apps" => Ok(PackageType::Apps),
      "modules" => Ok(PackageType::Modules),
      _ => Err(format!("Invalid package type: {}", s)),
    }
  }
}

#[napi(object)]
#[derive(Serialize, Deserialize, Clone)]
pub struct DuplicationReportData {
  pub translation_key: String,
  pub translation_value: String,
  pub file_path: String,
  pub duplication_type: String,
  pub occurrences_count: u16,
}

#[napi(object)]
#[derive(Serialize, Deserialize)]
pub struct GlobalReportResult {
  pub files_found: u16,
  pub inter_package_duplication: u16,
  pub common_translation_duplication: u16,
  pub external_projects_duplication: u16,
  pub total_duplication: u16,
}

#[napi(object)]
pub struct DetailedDuplicationReport {
  pub duplication: DuplicationType,
  pub translations: Vec<Translation>,
}

#[derive(Serialize, Deserialize)]
pub struct DetailedReportResult {
  pub global_report: GlobalReportResult,
  pub duplications: Vec<DuplicationReportData>,
}
