import 'dart:io';

/// Every file of the `crates` under `nativeDir` that a change must rebuild the native
/// library, as a list of file URIs.
///
/// The build hook's dependency list cannot name the crates' `src/` directories instead: the
/// tooling hashes a directory by the names of its direct children only, so editing a file
/// in a sub-folder (or any file's content) left a stale library bundled in the app.
List<Uri> nativeSources(Uri nativeDir, List<String> crates) => crates
    .map((crate) => Directory.fromUri(nativeDir.resolve('$crate/')))
    .where((directory) => directory.existsSync())
    .expand(
      (directory) => directory.listSync(recursive: true, followLinks: false),
    )
    .whereType<File>()
    .where((file) => !file.uri.pathSegments.contains('target'))
    .map((file) => file.uri)
    .toList(growable: false);
