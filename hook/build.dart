import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:hooks/hooks.dart';

import 'native_sources.dart';

const _assetName = 'services/local/ffi/fluoro_bindings.g.dart';

/// Builds the Fluoro native library (`native/fluoro-ffi`) with cargo and bundles it.
Future<void> main(List<String> args) => build(args, (input, output) async {
      if (!input.config.buildCodeAssets) {
        return;
      }

      final codeConfig = input.config.code;
      final nativeDir = input.packageRoot.resolve('native/');
      final nativeDirPath = nativeDir.toFilePath();
      final triple = _rustTriple(codeConfig.targetOS, codeConfig.targetArchitecture);

      final result = await Process.run(
        'cargo',
        [
          'build',
          '--release',
          '--package',
          'fluoro-ffi',
          '--manifest-path',
          '${nativeDirPath}Cargo.toml',
          if (triple != null) ...['--target', triple],
        ],
        runInShell: Platform.isWindows,
      );
      if (result.exitCode != 0) {
        throw Exception('cargo build failed:\n${result.stdout}\n${result.stderr}');
      }

      final libraryName = codeConfig.targetOS.dylibFileName('fluoro_ffi');
      final library = nativeDir.resolve(
        'target/${triple != null ? '$triple/' : ''}release/$libraryName',
      );

      output.assets.code.add(
        CodeAsset(
          package: input.packageName,
          name: _assetName,
          linkMode: DynamicLoadingBundled(),
          file: library,
        ),
      );

      output.dependencies.addAll(
        nativeSources(nativeDir, [
          'fluoro-core',
          'fluoro-ffi',
          'fluoro-helper',
          'fluoro-wim-sys',
        ]),
      );
      output.dependencies
        ..add(nativeDir.resolve('Cargo.toml'))
        ..add(nativeDir.resolve('Cargo.lock'));
    });

String? _rustTriple(OS os, Architecture architecture) {
  if (os == OS.windows) {
    return switch (architecture) {
      Architecture.x64 => 'x86_64-pc-windows-gnullvm',
      Architecture.arm64 => 'aarch64-pc-windows-gnullvm',
      _ => throw UnsupportedError('Unsupported target $os/$architecture'),
    };
  }

  final isHost = os == OS.current && architecture == Architecture.current;
  if (isHost) {
    return null;
  }

  return switch ((os, architecture)) {
    (OS.linux, Architecture.x64) => 'x86_64-unknown-linux-gnu',
    (OS.linux, Architecture.arm64) => 'aarch64-unknown-linux-gnu',
    (OS.macOS, Architecture.x64) => 'x86_64-apple-darwin',
    (OS.macOS, Architecture.arm64) => 'aarch64-apple-darwin',
    _ => throw UnsupportedError('Unsupported target $os/$architecture'),
  };
}
