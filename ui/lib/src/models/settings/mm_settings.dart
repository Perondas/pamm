import 'package:json_annotation/json_annotation.dart';

part 'mm_settings.g.dart';

@JsonSerializable()
class MmSettings {
  MmSettings({
    this.mmModeEnabled = false,
    this.ignoreOptionals = false,
    this.ignoreExternals = false,
    this.ignoreDisabledAddons = false,
  });

  bool mmModeEnabled;

  // Which of the user's preferences to leave out when launching.
  @JsonKey(readValue: _readIgnore)
  bool ignoreOptionals;
  @JsonKey(readValue: _readIgnore)
  bool ignoreExternals;
  @JsonKey(readValue: _readIgnore)
  bool ignoreDisabledAddons;

  /// Whether all preferences are ignored, or null if only some are.
  bool? get ignoreAll {
    final values = {ignoreOptionals, ignoreExternals, ignoreDisabledAddons};
    return values.length == 1 ? values.single : null;
  }

  void setIgnoreAll(bool value) {
    ignoreOptionals = value;
    ignoreExternals = value;
    ignoreDisabledAddons = value;
  }

  /// Settings saved before the preferences could be ignored individually only
  /// have a single `honorUserSettings` for all of them.
  static Object? _readIgnore(Map json, String key) =>
      json[key] ?? (json['honorUserSettings'] == false ? true : null);

  factory MmSettings.fromJson(Map<String, dynamic> json) =>
      _$MmSettingsFromJson(json);

  Map<String, dynamic> toJson() => _$MmSettingsToJson(this);
}
