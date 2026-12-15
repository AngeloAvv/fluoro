import 'package:fluoro/misc/mappers/customization_mapper.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/edit_customization.dart';
import 'package:fluoro/models/customization/get_customization.dart';
import 'package:fluoro/repositories/repository.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';

abstract interface class CustomizationRepository {
  /// The Customization chosen in earlier launches, or the first-run defaults.
  Future<Customization> get(GetCustomization params);

  /// Remembers the Customization for the next launches and returns it.
  Future<Customization> edit(EditCustomization params);
}

class const CustomizationRepositoryImpl({
  required final PreferencesService _preferencesService,
  required final CustomizationMapper _customizationMapper,
  required super.logger,
}) extends Repository implements CustomizationRepository {
  @override
  Future<Customization> get(GetCustomization params) => safeCode(() async {
    final dto = await _preferencesService.customization;

    return _customizationMapper.from(dto);
  });

  @override
  Future<Customization> edit(EditCustomization params) => safeCode(() async {
    await _preferencesService.setCustomization(
      _customizationMapper.toDTO(params.customization),
    );

    return params.customization;
  });
}
