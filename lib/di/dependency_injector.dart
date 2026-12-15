import 'dart:io' show Platform;

import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:pine/pine.dart';
import 'package:provider/provider.dart';
import 'package:provider/single_child_widget.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/repositories/customization_repository.dart';
import 'package:fluoro/repositories/drive_repository.dart';
import 'package:fluoro/repositories/flash_repository.dart';
import 'package:fluoro/repositories/image_repository.dart';
import 'package:fluoro/repositories/preferences_repository.dart';
import 'package:fluoro/misc/mappers/customization_mapper.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/repositories/regional_settings_repository.dart';
import 'package:fluoro/services/local/regional_settings/regional_settings_service.dart';
import 'package:fluoro/misc/mappers/drive_mapper.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/misc/mappers/flash_phase_mapper.dart';
import 'package:fluoro/misc/mappers/partition_scheme_mapper.dart';
import 'package:fluoro/misc/mappers/image_compression_mapper.dart';
import 'package:fluoro/misc/mappers/image_kind_mapper.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/services/local/drive/drive_service.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';
import 'package:fluoro/services/local/image/image_service.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:talker/talker.dart';

part 'blocs.dart';
part 'providers.dart';
part 'repositories.dart';

const _customizationMapper = CustomizationMapperImpl();
const _regionalSettingsMapper = RegionalSettingsMapperImpl();
const _driveMapper = DriveMapperImpl();
const _flashMapper = FlashMapperImpl(
        flashPhaseMapper: FlashPhaseMapperImpl(),
        partitionSchemeMapper: PartitionSchemeMapperImpl(),
        regionalSettingsMapper: RegionalSettingsMapperImpl(),
      );
const _imageMapper = ImageMapperImpl(
        imageKindMapper: ImageKindMapperImpl(),
        imageCompressionMapper: ImageCompressionMapperImpl(),
      );

class DependencyInjector extends StatelessWidget {
  final Widget child;

  const DependencyInjector({
    super.key,
    required this.child,
  });

  @override
  Widget build(BuildContext context) => DependencyInjectorHelper(
        blocs: _blocs,
        providers: _providers,
        repositories: _repositories,
        child: child,
      );
}
