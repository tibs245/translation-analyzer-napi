use std::path::Path;

pub fn is_package_in_paths(paths_to_compare: &[String], package_path: &str) -> bool {
  let pkg = Path::new(package_path);

  if pkg.is_absolute() {
    // For absolute package_path: check if it's under (or equal to) any absolute path in paths_to_compare
    paths_to_compare.iter().any(|p| {
      let candidate = Path::new(p);

      if !candidate.is_absolute() {
        return false;
      }
      pkg.starts_with(candidate)
    })
  } else {
    // For relative package_path: compare as paths (exact match)
    paths_to_compare.iter().any(|p| Path::new(p) == pkg)
  }
}
