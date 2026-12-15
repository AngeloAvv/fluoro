part of 'dependency_injector.dart';

final List<SingleChildWidget> _providers = [
  Provider<Talker>(
    create: (context) => Talker(),
  ),
  Provider<PreferencesService>(
    create: (context) => PreferencesServiceImpl(
      sharedPreferences: SharedPreferences.getInstance(),
      logger: context.read(),
    ),
  ),
  Provider<FluoroLibrary>.value(
    value: FluoroLibraryImpl(),
  ),
  Provider<FileSelectorPlatform>.value(
    value: FileSelectorPlatform.instance,
  ),
  Provider<ImageService>(
    create: (context) => ImageServiceImpl(
      fluoroLibrary: context.read(),
      imageMapper: _imageMapper,
      logger: context.read(),
    ),
  ),
  Provider<ImagePickerService>(
    create: (context) => ImagePickerServiceImpl(
      fileSelector: context.read(),
      imageMapper: _imageMapper,
      logger: context.read(),
    ),
  ),
  Provider<DriveService>(
    create: (context) => DriveServiceImpl(
      fluoroLibrary: context.read(),
      driveMapper: _driveMapper,
      logger: context.read(),
    ),
  ),
  Provider<RegionalSettingsService>(
    create: (context) => RegionalSettingsServiceImpl(
      fluoroLibrary: context.read(),
      regionalSettingsMapper: _regionalSettingsMapper,
      isWindowsHost: Platform.isWindows,
      logger: context.read(),
    ),
  ),
  Provider<FlashService>(
    create: (context) => FlashServiceImpl(
      fluoroLibrary: context.read(),
      flashMapper: _flashMapper,
      logger: context.read(),
    ),
  ),
];
