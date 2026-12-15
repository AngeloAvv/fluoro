import 'package:bloc_test/bloc_test.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';

class MockImageBloc extends MockBloc<ImageEvent, ImageState>
    implements ImageBloc {}

class MockDriveCubit extends MockCubit<DriveState> implements DriveCubit {}

class MockFlashCubit extends MockCubit<FlashState> implements FlashCubit {}

class MockPreferencesBloc extends MockBloc<PreferencesEvent, PreferencesState>
    implements PreferencesBloc {}

class MockCustomizationBloc extends MockBloc<CustomizationEvent, CustomizationState>
    implements CustomizationBloc {}

class MockRegionalSettingsBloc extends MockBloc<RegionalSettingsEvent, RegionalSettingsState>
    implements RegionalSettingsBloc {}
