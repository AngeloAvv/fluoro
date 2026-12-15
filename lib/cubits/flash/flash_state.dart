part of 'flash_cubit.dart';

@freezed
sealed class FlashState with _$FlashState {
  /// No Flash: none was requested yet, or the last one was left.
  const factory FlashState.initial() = InitialFlashState;

  /// The Flash onto [drive] was requested; nothing was reported yet.
  const factory FlashState.creating(Drive drive) = CreatingFlashState;

  /// The Flash onto [drive] is running.
  const factory FlashState.progressed(Drive drive, FlashProgress progress) =
      ProgressedFlashState;

  /// The Drive is flashed and ejected.
  const factory FlashState.created() = CreatedFlashState;

  const factory FlashState.errorCreating(LocalizedError error) =
      ErrorCreatingFlashState;

  /// The user asked to cancel; the core has not stopped yet.
  const factory FlashState.deleting() = DeletingFlashState;

  /// The Flash stopped on request. The Drive is left as it was when it stopped.
  const factory FlashState.deleted() = DeletedFlashState;

  /// The cancellation could not be requested: the Flash goes on.
  const factory FlashState.errorDeleting(Drive drive, LocalizedError error) =
      ErrorDeletingFlashState;
}
