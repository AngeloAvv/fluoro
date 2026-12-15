part of 'drive_cubit.dart';

@freezed
sealed class DriveState with _$DriveState {
  const factory DriveState.initial() = InitialDriveState;

  const factory DriveState.watching() = WatchingDriveState;

  const factory DriveState.watched(List<Drive> drives) = WatchedDriveState;

  const factory DriveState.empty() = EmptyDriveState;

  const factory DriveState.errorWatching(LocalizedError error) =
      ErrorWatchingDriveState;
}

extension DriveStateDrives on DriveState {
  /// The Drives the state holds; none until they are listed.
  List<Drive> get drives => switch (this) {
    WatchedDriveState(:final drives) => drives,
    _ => const [],
  };
}
