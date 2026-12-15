/// Binary size units, from bytes to terabytes.
extension ByteSize on int {
  static const _units = ['B', 'KB', 'MB', 'GB', 'TB'];
  static const _unitStep = 1024;

  /// The size in the largest binary unit that keeps the number readable (`4.7 GB`).
  String get formattedBytes {
    var value = toDouble();
    var unit = 0;

    while (value >= _unitStep && unit < _units.length - 1) {
      value /= _unitStep;
      unit++;
    }

    return unit == 0
        ? '${value.toInt()} ${_units[unit]}'
        : '${value.toStringAsFixed(1)} ${_units[unit]}';
  }
}
