import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';

part 'partition_scheme_mapper.g.dart';

/// Converts [PartitionScheme] into the native `FLUORO_PARTITION_SCHEME_*` wire values (see
/// `fluoro.h`).
@Mapper()
abstract class PartitionSchemeMapper {
  const PartitionSchemeMapper();

  @ValueMapping(source: 'mbr', target: '0')
  @ValueMapping(source: 'gpt', target: '1')
  int toRaw(PartitionScheme scheme);
}
