import 'package:proper_filesize/proper_filesize.dart';

/// Formats a byte count as a human readable size (e.g. `1.5 MB`).
///
/// [FileSize.fromBytes] picks its unit from the raw value, so negative sizes
/// always fall back to bytes (e.g. `-1500000 B`). Format the magnitude and
/// prepend the sign ourselves instead.
String formatFileSize(num bytes) {
  final formatted = FileSize.fromBytes(bytes.abs()).toString();
  return bytes < 0 ? '-$formatted' : formatted;
}
