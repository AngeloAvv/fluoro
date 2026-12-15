import 'dart:async';
import 'dart:ffi' as ffi;
import 'dart:isolate';

import 'package:ffi/ffi.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/errors/regional_settings_error.dart';
import 'package:fluoro/services/local/ffi/fluoro_bindings.g.dart' as native;
import 'package:fluoro/services/local/ffi/native_drive.dart';
import 'package:fluoro/services/local/ffi/native_flash_progress.dart';
import 'package:fluoro/services/local/ffi/native_flash_request.dart';
import 'package:fluoro/services/local/ffi/native_image_info.dart';
import 'package:fluoro/services/local/ffi/native_regional_settings.dart';

/// The only place that touches `dart:ffi`: a Dart view of the Fluoro C ABI.
///
/// Every method hides pointers and status codes; failures are thrown as typed errors.
abstract interface class FluoroLibrary {
  /// Inspects the Image at [path]; throws an [ImageError] when it cannot be read or
  /// is not a disk image.
  Future<NativeImageInfo> inspectImage(String path);

  /// Lists the connected Drives, internal disks and the system disk included; throws a
  /// [DriveError] when the OS cannot list them.
  Future<List<NativeDrive>> listDrives();

  /// The regional settings of the Windows user running the app, or `null` when the host is
  /// not Windows; throws a [RegionalSettingsError] when Windows would not tell.
  Future<NativeRegionalSettings?> currentRegionalSettings();

  /// Emits an event whenever the Drives may have changed (plugged, removed). The native
  /// notification lives as long as the stream is listened to.
  Stream<void> watchDrives();

  /// Flashes the Image onto the Drive the [request] names, emitting every phase change
  /// and progress report. The stream closes when the Flash succeeded and ends with a
  /// [FlashError] when it failed or was cancelled. Cancelling the subscription stops the
  /// Flash. With `verify`, the Drive is read back and compared with the Image after writing.
  /// The regional settings are the values [currentRegionalSettings] returned.
  Stream<NativeFlashProgress> flash(NativeFlashRequest request);

  /// Asks the Flash running onto the Drive [driveId] to stop at the next opportunity. The
  /// stream of that Flash then ends with a [FlashError] whose reason is `cancelled`. Does
  /// nothing when no Flash runs onto that Drive.
  Future<void> cancelFlash(String driveId);
}

class FluoroLibraryImpl implements FluoroLibrary {
  FluoroLibraryImpl();

  final Map<String, ffi.Pointer<native.FluoroFlash>> _flashes = {};

  @override
  Future<NativeImageInfo> inspectImage(String path) =>
      Isolate.run(() => _inspectImage(path));

  @override
  Future<List<NativeDrive>> listDrives() =>
      Isolate.run(_listDrives);

  @override
  Future<NativeRegionalSettings?> currentRegionalSettings() =>
      Isolate.run(_currentRegionalSettings);

  @override
  Stream<void> watchDrives() {
    late final StreamController<void> controller;
    ffi.NativeCallable<native.FluoroDrivesChangedCallbackFunction>? callable;
    ffi.Pointer<native.FluoroDrivesWatch>? watch;

    void stop() {
      final handle = watch;
      if (handle != null) {
        native.fluoro_drives_watch_stop(handle);
        watch = null;
      }
      callable?.close();
      callable = null;
      controller.close();
    }

    void start() {
      final listener =
          ffi.NativeCallable<
            native.FluoroDrivesChangedCallbackFunction
          >.listener((ffi.Pointer<ffi.Void> _) {
            if (!controller.isClosed) {
              controller.add(null);
            }
          });
      final out = calloc<ffi.Pointer<native.FluoroDrivesWatch>>();

      try {
        final status = native.fluoro_drives_watch(
          listener.nativeFunction,
          ffi.nullptr,
          out,
        );
        if (status != native.FLUORO_STATUS_OK) {
          listener.close();
          controller.addError(DriveError(_driveReasonOf(status)));

          return;
        }
        callable = listener;
        watch = out.value;
      } finally {
        calloc.free(out);
      }
    }

    controller = StreamController<void>(onListen: start, onCancel: stop);

    return controller.stream;
  }

  @override
  Stream<NativeFlashProgress> flash(NativeFlashRequest request) {
    final NativeFlashRequest(
      :imagePath,
      :driveId,
      :verify,
      :removeRequirements,
      :removeOnlineAccount,
      :skipPrivacyQuestions,
      :disableBitLocker,
      :localAccountName,
      :regionalSettings,
      :partitionScheme,
      :volumeLabel,
    ) = request;

    late final StreamController<NativeFlashProgress> controller;
    ffi.NativeCallable<native.FluoroFlashEventCallbackFunction>? callable;
    ffi.Pointer<native.FluoroFlash>? handle;

    Future<void> release() async {
      final flash = handle;
      final listener = callable;
      _flashes.remove(driveId);
      handle = null;
      callable = null;
      if (flash != null) {
        await _freeFlash(flash.address);
      }
      listener?.close();
    }

    void onEvent(
      ffi.Pointer<ffi.Void> _,
      int event,
      int phase,
      int bytesDone,
      int bytesTotal,
      int elapsedMs,
      int error,
    ) {
      if (controller.isClosed) {
        return;
      }
      switch (event) {
        case native.FLUORO_FLASH_EVENT_PHASE_STARTED:
        case native.FLUORO_FLASH_EVENT_PROGRESS:
          controller.add(
            NativeFlashProgress(
              phase: phase,
              bytesDone: bytesDone,
              bytesTotal: bytesTotal,
              elapsedMs: elapsedMs,
            ),
          );
        case native.FLUORO_FLASH_EVENT_SUCCEEDED:
          controller.close();
        case native.FLUORO_FLASH_EVENT_CANCELLED:
          controller.addError(FlashError(FlashErrorReason.cancelled));
          controller.close();
        default:
          controller.addError(FlashError(_flashReasonOf(error)));
          controller.close();
      }
    }

    Future<void> start() async {
      final listener =
          ffi.NativeCallable<native.FluoroFlashEventCallbackFunction>.listener(
            onEvent,
          );
      final request = calloc<native.FluoroFlashRequest>();
      final imagePathPointer = imagePath.toNativeUtf8();
      final driveIdPointer = driveId.toNativeUtf8();
      final volumeLabelPointer = volumeLabel?.toNativeUtf8();
      final out = calloc<ffi.Pointer<native.FluoroFlash>>();
      final accountPointer = localAccountName?.toNativeUtf8();
      request.ref.local_account_name =
          accountPointer?.cast<ffi.Char>() ?? ffi.nullptr;
      final languagePointer = regionalSettings?.language.toNativeUtf8();
      final inputLocalePointer = regionalSettings?.inputLocale.toNativeUtf8();
      final timeZonePointer = regionalSettings?.timeZone.toNativeUtf8();
      request.ref.regional_language =
          languagePointer?.cast<ffi.Char>() ?? ffi.nullptr;
      request.ref.regional_input_locale =
          inputLocalePointer?.cast<ffi.Char>() ?? ffi.nullptr;
      request.ref.regional_time_zone =
          timeZonePointer?.cast<ffi.Char>() ?? ffi.nullptr;
      request.ref.image_path = imagePathPointer.cast<ffi.Char>();
      request.ref.drive_id = driveIdPointer.cast<ffi.Char>();
      request.ref.verify = verify ? 1 : 0;
      request.ref.customization =
          (removeRequirements
              ? native.FLUORO_CUSTOMIZATION_REMOVE_REQUIREMENTS
              : 0) |
          (removeOnlineAccount
              ? native.FLUORO_CUSTOMIZATION_REMOVE_ONLINE_ACCOUNT
              : 0) |
          (skipPrivacyQuestions
              ? native.FLUORO_CUSTOMIZATION_SKIP_PRIVACY_QUESTIONS
              : 0) |
          (disableBitLocker
              ? native.FLUORO_CUSTOMIZATION_DISABLE_BITLOCKER
              : 0);
      request.ref.partition_scheme = partitionScheme;
      request.ref.volume_label =
          volumeLabelPointer?.cast<ffi.Char>() ?? ffi.nullptr;

      try {
        final status = native.fluoro_flash_start(
          request,
          listener.nativeFunction,
          ffi.nullptr,
          out,
        );
        if (status != native.FLUORO_STATUS_OK) {
          listener.close();
          controller.addError(FlashError(FlashErrorReason.internal));
          await controller.close();

          return;
        }
        callable = listener;
        handle = out.value;
        _flashes[driveId] = out.value;
      } finally {
        calloc.free(out);
        for (final pointer in [
          accountPointer,
          languagePointer,
          inputLocalePointer,
          timeZonePointer,
        ]) {
          if (pointer != null) {
            calloc.free(pointer);
          }
        }
        if (volumeLabelPointer != null) {
          calloc.free(volumeLabelPointer);
        }
        calloc.free(driveIdPointer);
        calloc.free(imagePathPointer);
        calloc.free(request);
      }
    }

    controller = StreamController<NativeFlashProgress>(
      onListen: start,
      onCancel: release,
    );

    return controller.stream;
  }

  @override
  Future<void> cancelFlash(String driveId) async {
    final flash = _flashes[driveId];
    if (flash != null) {
      native.fluoro_flash_cancel(flash);
    }
  }
}

NativeRegionalSettings? _currentRegionalSettings() {
  final settings = calloc<native.FluoroRegionalSettings>();

  try {
    final status = native.fluoro_current_regional_settings(settings);

    return switch (status) {
      native.FLUORO_STATUS_OK => NativeRegionalSettings(
        language: settings.ref.language.cast<Utf8>().toDartString(),
        inputLocale: settings.ref.input_locale.cast<Utf8>().toDartString(),
        timeZone: settings.ref.time_zone.cast<Utf8>().toDartString(),
      ),
      native.FLUORO_STATUS_UNSUPPORTED => null,
      native.FLUORO_STATUS_REGIONAL_SETTINGS_UNAVAILABLE =>
        throw RegionalSettingsError(RegionalSettingsErrorReason.unavailable),
      _ => throw RegionalSettingsError(RegionalSettingsErrorReason.internal),
    };
  } finally {
    native.fluoro_regional_settings_free(settings);
    calloc.free(settings);
  }
}

List<NativeDrive> _listDrives() {
  final list = calloc<native.FluoroDriveList>();

  try {
    final status = native.fluoro_list_drives(list);

    if (status != native.FLUORO_STATUS_OK) {
      throw DriveError(_driveReasonOf(status));
    }

    return List<NativeDrive>.generate(list.ref.len, (index) {
      final drive = list.ref.items[index];

      return NativeDrive(
        id: drive.id.cast<Utf8>().toDartString(),
        name: drive.name.cast<Utf8>().toDartString(),
        sizeBytes: drive.size_bytes,
        devicePath: drive.device_path.cast<Utf8>().toDartString(),
        removable: drive.removable,
        usb: drive.usb,
        system: drive.system,
      );
    }, growable: false);
  } finally {
    native.fluoro_drive_list_free(list);
    calloc.free(list);
  }
}

DriveErrorReason _driveReasonOf(int status) => switch (status) {
  native.FLUORO_STATUS_UNSUPPORTED => DriveErrorReason.unsupported,
  native.FLUORO_STATUS_DRIVES_UNAVAILABLE => DriveErrorReason.unavailable,
  _ => DriveErrorReason.internal,
};

Future<void> _freeFlash(int address) => Isolate.run(
  () => native.fluoro_flash_free(
    ffi.Pointer<native.FluoroFlash>.fromAddress(address),
  ),
);

FlashErrorReason _flashReasonOf(int error) => switch (error) {
  native.FLUORO_FLASH_ERROR_SYSTEM_DRIVE => FlashErrorReason.systemDrive,
  native.FLUORO_FLASH_ERROR_DRIVE_TOO_SMALL => FlashErrorReason.driveTooSmall,
  native.FLUORO_FLASH_ERROR_DRIVE_NOT_FOUND => FlashErrorReason.driveNotFound,
  native.FLUORO_FLASH_ERROR_IMAGE_UNREADABLE =>
    FlashErrorReason.imageUnreadable,
  native.FLUORO_FLASH_ERROR_UNSUPPORTED => FlashErrorReason.unsupported,
  native.FLUORO_FLASH_ERROR_ACCESS_DENIED => FlashErrorReason.accessDenied,
  native.FLUORO_FLASH_ERROR_ACCESS_UNAVAILABLE =>
    FlashErrorReason.accessUnavailable,
  native.FLUORO_FLASH_ERROR_UNMOUNT_FAILED => FlashErrorReason.unmountFailed,
  native.FLUORO_FLASH_ERROR_WRITE_FAILED => FlashErrorReason.writeFailed,
  native.FLUORO_FLASH_ERROR_DRIVE_REMOVED => FlashErrorReason.driveRemoved,
  native.FLUORO_FLASH_ERROR_VERIFICATION_FAILED =>
    FlashErrorReason.verificationFailed,
  native.FLUORO_FLASH_ERROR_EJECT_FAILED => FlashErrorReason.ejectFailed,
  native.FLUORO_FLASH_ERROR_CUSTOMIZATION_FAILED =>
    FlashErrorReason.customizationFailed,
  native.FLUORO_FLASH_ERROR_NOT_ENOUGH_TEMPORARY_SPACE =>
    FlashErrorReason.notEnoughTemporarySpace,
  native.FLUORO_FLASH_ERROR_CONVERSION_FAILED =>
    FlashErrorReason.conversionFailed,
  _ => FlashErrorReason.internal,
};

NativeImageInfo _inspectImage(String path) {
  final pathPointer = path.toNativeUtf8();
  final info = calloc<native.FluoroImageInfo>();

  try {
    final status = native.fluoro_inspect_image(
      pathPointer.cast<ffi.Char>(),
      info,
    );

    if (status != native.FLUORO_STATUS_OK) {
      throw ImageError(_reasonOf(status));
    }

    return NativeImageInfo(
      path: path,
      kind: info.ref.kind,
      sizeBytes: info.ref.size_bytes,
      volumeLabel: _stringOrNull(info.ref.volume_label),
      installImagePath: _stringOrNull(info.ref.install_image_path),
      installImageSizeBytes: info.ref.install_image_size_bytes,
      compression: info.ref.compression,
      sizeIsExact: info.ref.size_is_exact,
    );
  } finally {
    native.fluoro_image_info_free(info);
    calloc.free(info);
    calloc.free(pathPointer);
  }
}

String? _stringOrNull(ffi.Pointer<ffi.Char> pointer) =>
    pointer == ffi.nullptr ? null : pointer.cast<Utf8>().toDartString();

ImageErrorReason _reasonOf(int status) => switch (status) {
  native.FLUORO_STATUS_UNREADABLE => ImageErrorReason.unreadable,
  native.FLUORO_STATUS_NOT_AN_IMAGE => ImageErrorReason.notAnImage,
  _ => ImageErrorReason.internal,
};
