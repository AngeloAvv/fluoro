import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/flash/flash_phase.dart';

part 'flash_phase_mapper.g.dart';

/// Converts the native `FLUORO_FLASH_PHASE_*` wire values (see `fluoro.h`) into [FlashPhase].
@Mapper()
abstract class FlashPhaseMapper {
  const FlashPhaseMapper();

  @ValueMapping(source: '1', target: 'writing')
  @ValueMapping(source: '3', target: 'verifying')
  @ValueMapping(source: '2', target: 'finishing')
  @ValueMapping(source: '4', target: 'partitioning')
  @ValueMapping(source: '5', target: 'formatting')
  @ValueMapping(source: '6', target: 'copying')
  @ValueMapping(source: '7', target: 'splitting')
  @ValueMapping(source: '8', target: 'customizing')
  @ValueMapping(source: '9', target: 'converting')
  @ValueMapping(source: ValueMapping.anyRemaining, target: 'preparing')
  FlashPhase fromRaw(int raw);
}
