part of 'dependency_injector.dart';

final List<RepositoryProvider> _repositories = [
  RepositoryProvider<PreferencesRepository>(
    create: (context) => PreferencesRepositoryImpl(
      preferencesService: context.read(),
      logger: context.read(),
    ),
  ),
  RepositoryProvider<CustomizationRepository>(
    create: (context) => CustomizationRepositoryImpl(
      preferencesService: context.read(),
      customizationMapper: _customizationMapper,
      logger: context.read(),
    ),
  ),
  RepositoryProvider<RegionalSettingsRepository>(
    create: (context) => RegionalSettingsRepositoryImpl(
      regionalSettingsService: context.read(),
      regionalSettingsMapper: _regionalSettingsMapper,
      logger: context.read(),
    ),
  ),
  RepositoryProvider<ImageRepository>(
    create: (context) => ImageRepositoryImpl(
      imageService: context.read(),
      imagePickerService: context.read(),
      imageMapper: _imageMapper,
      logger: context.read(),
    ),
  ),
  RepositoryProvider<DriveRepository>(
    create: (context) => DriveRepositoryImpl(
      driveService: context.read(),
      driveMapper: _driveMapper,
      logger: context.read(),
    ),
  ),
  RepositoryProvider<FlashRepository>(
    create: (context) => FlashRepositoryImpl(
      flashService: context.read(),
      flashMapper: _flashMapper,
      logger: context.read(),
    ),
  ),
];
