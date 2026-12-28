// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mm_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MmSettings _$MmSettingsFromJson(Map<String, dynamic> json) => MmSettings(
  mmModeEnabled: json['mmModeEnabled'] as bool? ?? false,
  ignoreOptionals:
      MmSettings._readIgnore(json, 'ignoreOptionals') as bool? ?? false,
  ignoreExternals:
      MmSettings._readIgnore(json, 'ignoreExternals') as bool? ?? false,
  ignoreDisabledAddons:
      MmSettings._readIgnore(json, 'ignoreDisabledAddons') as bool? ?? false,
);

Map<String, dynamic> _$MmSettingsToJson(MmSettings instance) =>
    <String, dynamic>{
      'mmModeEnabled': instance.mmModeEnabled,
      'ignoreOptionals': instance.ignoreOptionals,
      'ignoreExternals': instance.ignoreExternals,
      'ignoreDisabledAddons': instance.ignoreDisabledAddons,
    };
