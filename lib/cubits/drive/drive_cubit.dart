import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/repositories/drive_repository.dart';

part 'drive_cubit.freezed.dart';
part 'drive_state.dart';

/// The DriveCubit: the Drives connected to the computer, kept up to date.
class DriveCubit({
  required final DriveRepository _driveRepository,
}) extends Cubit<DriveState> {
  this : super(const DriveState.initial());

  StreamSubscription<List<Drive>>? _watchSubscription;

  /// Starts listing the Drives; the state follows every plug and unplug.
  void watch() {
    _watchSubscription?.cancel();
    emit(const DriveState.watching());

    _watchSubscription = _driveRepository.watch().listen(
      (drives) => emit(
        drives.isEmpty ? const DriveState.empty() : DriveState.watched(drives),
      ),
      onError: (Object error) => emit(
        DriveState.errorWatching(
          error is LocalizedError ? error : GenericError(),
        ),
      ),
    );
  }

  @override
  Future<void> close() {
    _watchSubscription?.cancel();

    return super.close();
  }
}

extension DriveCubitExtension on BuildContext {
  /// Extension method used to get the [DriveCubit] instance
  DriveCubit get driveCubit => read<DriveCubit>();

  /// Extension method used to watch the [DriveCubit] instance: the widget rebuilds on every state.
  DriveCubit get watchDriveCubit => watch<DriveCubit>();
}
