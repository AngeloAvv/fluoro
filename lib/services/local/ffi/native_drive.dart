/// Plain Dart copy of the native `FluoroDrive` struct, free of any `dart:ffi` type.
class NativeDrive {
  final String id;
  final String name;
  final int sizeBytes;
  final String devicePath;
  final bool removable;
  final bool usb;
  final bool system;

  const NativeDrive({
    required this.id,
    required this.name,
    required this.sizeBytes,
    required this.devicePath,
    required this.removable,
    required this.usb,
    required this.system,
  });
}
