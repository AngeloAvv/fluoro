/// Plain Dart copy of one native Flash progress event, free of any `dart:ffi` type.
class NativeFlashProgress {
  final int phase;
  final int bytesDone;
  final int bytesTotal;
  final int elapsedMs;

  const NativeFlashProgress({
    required this.phase,
    required this.bytesDone,
    required this.bytesTotal,
    required this.elapsedMs,
  });
}
