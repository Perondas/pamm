import 'package:material_ui/material_ui.dart';
import 'package:pamm_ui/src/rust/api/commands/disabled_addons/load_addons_with_disabled_status.dart';
import 'package:pamm_ui/src/rust/api/commands/disabled_addons/store_disabled_addons.dart';

class DisabledAddonsList extends StatefulWidget {
  const DisabledAddonsList(this.repotPath, this.packName, {super.key});

  final String repotPath;
  final String packName;

  @override
  State<DisabledAddonsList> createState() => _DisabledAddonsListState();
}

class _DisabledAddonsListState extends State<DisabledAddonsList> {
  bool loading = true;
  List<Addon> addons = [];

  @override
  void initState() {
    super.initState();
    _loadDisabledAddons();
  }

  Future<void> _loadDisabledAddons() async {
    setState(() => loading = true);
    try {
      final addons = await loadAddonsWithDisabledStatus(
        repotPath: widget.repotPath,
        packName: widget.packName,
      );
      addons.sort((a, b) => a.name.compareTo(b.name));
      if (!mounted) return;
      setState(() {
        this.addons = addons;
        loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(
        context,
      ).showSnackBar(SnackBar(content: Text('Failed to load addons: $e')));
    }
  }

  Future<void> _saveDisabledAddons() async {
    var disabled = addons
        .where((addon) => addon.disabled)
        .map((addon) => addon.name)
        .toList();

    try {
      await storeDisabledAddons(
        repotPath: widget.repotPath,
        packName: widget.packName,
        disabledAddons: disabled,
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(
        context,
      ).showSnackBar(SnackBar(content: Text('Failed to save addons: $e')));
    }
  }

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      child: Column(
        children: [
          if (loading) CircularProgressIndicator(),
          for (int i = 0; i < addons.length; i++)
            SwitchListTile(
              title: Text(addons[i].name),
              value: addons[i].disabled,
              onChanged: (value) {
                setState(() {
                  addons.setRange(i, i + 1, [
                    Addon(name: addons[i].name, disabled: value),
                  ]);
                });
                _saveDisabledAddons();
              },
            ),
        ],
      ),
    );
  }
}
