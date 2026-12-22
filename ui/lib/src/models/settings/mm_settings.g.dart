// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mm_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MmSettings _$MmSettingsFromJson(Map<String, dynamic> json) => MmSettings(
  mmModeEnabled: json['mmModeEnabled'] as bool? ?? false,
  honorUserSettings: json['honorUserSettings'] as bool? ?? true,
);

Map<String, dynamic> _$MmSettingsToJson(MmSettings instance) =>
    <String, dynamic>{
      'mmModeEnabled': instance.mmModeEnabled,
      'honorUserSettings': instance.honorUserSettings,
    };
