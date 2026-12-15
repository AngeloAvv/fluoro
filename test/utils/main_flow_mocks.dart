import 'package:bloc_test/bloc_test.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/models/customization/customization.dart';

import 'mocks.dart';

/// Everything the step pages read from above the router, as mocks: on a Linux host, with
/// nothing chosen, flashed or listed yet.
class MainFlowMocks {
  final image = MockImageBloc();
  final drive = MockDriveCubit();
  final flash = MockFlashCubit();
  final preferences = MockPreferencesBloc();
  final customization = MockCustomizationBloc();
  final regionalSettings = MockRegionalSettingsBloc();

  MainFlowMocks() {
    whenListen(
      image,
      const Stream<ImageState>.empty(),
      initialState: const ImageState.initial(),
    );
    whenListen(
      drive,
      const Stream<DriveState>.empty(),
      initialState: const DriveState.empty(),
    );
    whenListen(
      flash,
      const Stream<FlashState>.empty(),
      initialState: const FlashState.initial(),
    );
    whenListen(
      preferences,
      const Stream<PreferencesState>.empty(),
      initialState: const PreferencesState.fetched(
        theme: ThemeMode.system,
        verifyAfterFlash: true,
      ),
    );
    whenListen(
      customization,
      const Stream<CustomizationState>.empty(),
      initialState: const CustomizationState.got(Customization()),
    );
    whenListen(
      regionalSettings,
      const Stream<RegionalSettingsState>.empty(),
      initialState: const RegionalSettingsState.got(null),
    );
  }

  List<BlocProvider<StateStreamableSource<Object?>>> get providers => [
    BlocProvider<ImageBloc>.value(value: image),
    BlocProvider<DriveCubit>.value(value: drive),
    BlocProvider<FlashCubit>.value(value: flash),
    BlocProvider<PreferencesBloc>.value(value: preferences),
    BlocProvider<CustomizationBloc>.value(value: customization),
    BlocProvider<RegionalSettingsBloc>.value(value: regionalSettings),
  ];
}
