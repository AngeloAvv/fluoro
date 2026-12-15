import 'dart:io';
import 'dart:typed_data';

const _sector = 2048;

/// Writes a tiny but valid hybrid Linux ISO (ISO 9660 with an MBR boot record) in [directory]
/// and returns it. Real Images are far too big to commit; this is the smallest thing the
/// Rust core classifies as `HybridLinux`.
File writeHybridLinuxIso(Directory directory, {required String label}) {
  final bytes = Uint8List(19 * _sector);
  final pvd = 16 * _sector;
  bytes[pvd] = 1;
  bytes.setRange(pvd + 1, pvd + 6, 'CD001'.codeUnits);
  bytes[pvd + 6] = 1;
  bytes.setRange(pvd + 40, pvd + 72, label.padRight(32).codeUnits);
  final root = pvd + 156;
  bytes[root] = 34;
  _bothEndian(bytes, root + 2, 18);
  _bothEndian(bytes, root + 10, _sector);
  bytes[root + 25] = 2;
  bytes[root + 32] = 1;
  bytes[17 * _sector] = 255;
  bytes.setRange(17 * _sector + 1, 17 * _sector + 6, 'CD001'.codeUnits);
  bytes[446 + 4] = 0x17;
  bytes[510] = 0x55;
  bytes[511] = 0xAA;

  return File('${directory.path}/linux.iso')..writeAsBytesSync(bytes);
}

void _bothEndian(Uint8List bytes, int offset, int value) {
  ByteData.sublistView(bytes)
    ..setUint32(offset, value, Endian.little)
    ..setUint32(offset + 4, value, Endian.big);
}
