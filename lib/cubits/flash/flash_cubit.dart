import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart'
    hide RepositoryError;
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/repositories/flash_repository.dart';

part 'flash_cubit.freezed.dart';
part 'flash_state.dart';

/// The FlashCubit: the Flash of an Image onto a Drive, from the request to the ejected Drive.
///
/// The steps before it (Image, Customization, Drive) are routes of the main page, not state
/// of the Flash.
class FlashCubit({required final FlashRepository _flashRepository})
    extends Cubit<FlashState> {
  this : super(const FlashState.initial());

  StreamSubscription<FlashProgress>? _createSubscription;

  /// Starts the Flash described by [params]; the state follows it until it ends.
  void create(CreateFlash params) {
    _createSubscription?.cancel();
    emit(FlashState.creating(params.drive));

    _createSubscription = _flashRepository
        .create(params)
        .listen(
          (progress) {
            if (state is! DeletingFlashState) {
              emit(FlashState.progressed(params.drive, progress));
            }
          },
          onError: (Object error) => emit(
            _isCancelled(error)
                ? const FlashState.deleted()
                : FlashState.errorCreating(
                    error is LocalizedError ? error : GenericError(),
                  ),
          ),
          onDone: () {
            if (state is! ErrorCreatingFlashState &&
                state is! DeletedFlashState) {
              emit(const FlashState.created());
            }
          },
        );
  }

  /// Cancels the running Flash: the state follows the core until it has stopped.
  void delete(DeleteFlash params) {
    if (state is! CreatingFlashState &&
        state is! ProgressedFlashState &&
        state is! ErrorDeletingFlashState) {
      return;
    }
    emit(const FlashState.deleting());
    _delete(params);
  }

  Future<void> _delete(DeleteFlash params) async {
    try {
      await _flashRepository.delete(params);
    } on LocalizedError catch (error) {
      if (state is DeletingFlashState) {
        emit(FlashState.errorDeleting(params.drive, error));
      }
    } catch (_) {
      if (state is DeletingFlashState) {
        emit(FlashState.errorDeleting(params.drive, GenericError()));
      }
    }
  }

  bool _isCancelled(Object error) => switch (error) {
    RepositoryError(error: FlashError(reason: FlashErrorReason.cancelled)) =>
      true,
    FlashError(reason: FlashErrorReason.cancelled) => true,
    _ => false,
  };

  /// Forgets the last Flash, once the user has left it ("Back", "Flash another").
  void reset() {
    _createSubscription?.cancel();
    emit(const FlashState.initial());
  }

  @override
  Future<void> close() {
    _createSubscription?.cancel();

    return super.close();
  }
}

extension FlashCubitExtension on BuildContext {
  /// Extension method used to get the [FlashCubit] instance
  FlashCubit get flashCubit => read<FlashCubit>();

  /// Extension method used to watch the [FlashCubit] instance: the widget rebuilds on every state.
  FlashCubit get watchFlashCubit => watch<FlashCubit>();
}
