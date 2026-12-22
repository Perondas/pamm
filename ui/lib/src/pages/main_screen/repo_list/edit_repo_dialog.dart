import 'dart:io';
import 'dart:async';

import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';
import 'package:pamm_ui/src/models/repo_with_path.dart';
import 'package:pamm_ui/src/rust/api/commands/init_from_remote.dart';
import 'package:pamm_ui/src/rust/api/commands/user_repo_settings/load_settings.dart';
import 'package:pamm_ui/src/rust/api/commands/user_repo_settings/save_settings.dart';
import 'package:pamm_ui/src/rust/api/commands/user_repo_settings.dart';
import 'package:pamm_ui/src/services/repo_path_store.dart';
import 'package:pamm_ui/src/widgets/confirm_dialog.dart';

class EditRepoDialog extends StatefulWidget {
  const EditRepoDialog(this.selectedRepo, {super.key});

  final RepoWithPath selectedRepo;

  String get path => selectedRepo.path;

  RepoConfig get repo => selectedRepo.repo;

  @override
  State<EditRepoDialog> createState() => _EditRepoDialogState();
}

class _EditRepoDialogState extends State<EditRepoDialog> {
  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(
        'Edit ${widget.repo.name}',
        style: Theme.of(context).textTheme.headlineLarge,
      ),
      content: SizedBox(
        width: 600,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              SelectableText(
                'Repository Path: ${widget.path}',
                style: TextStyle(fontWeight: FontWeight.bold),
              ),
              SizedBox(height: 16),
              if (widget.repo.description.isNotEmpty) ...[
                Text('Description: ${widget.repo.description}'),
              ],
              buildMoveButton(context),
              SizedBox(height: 16),
              buildRemoteEdit(context),
              SizedBox(height: 16),
              buildDeleteButton(context),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text('Close'),
        ),
      ],
    );
  }

  Widget buildDeleteButton(BuildContext context) {
    return FilledButton(
      onPressed: () async {
        final confirm =
            await showDialog<bool?>(
              context: context,
              builder: (_) => ConfirmDialog(
                content:
                    'Are you sure you want to delete the repository "${widget.repo.name}"? This will not delete the files on disk.',
              ),
            ) ??
            false;

        if (confirm) {
          await RepoPathStore.remove(widget.path);
          if (!mounted) return;
          Navigator.of(context).pop();
        }
      },
      style: ButtonStyle(
        backgroundColor: WidgetStateProperty.all(Colors.redAccent),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.delete_forever),
          SizedBox(width: 8),
          Text("Delete ${widget.repo.name}"),
        ],
      ),
    );
  }

  Widget buildMoveButton(BuildContext context) {
    return FilledButton(
      onPressed: () async {
        final confirm =
            await showDialog<bool?>(
              context: context,
              builder: (_) => ConfirmDialog(
                content:
                    'Are you sure you want to move the repository "${widget.repo.name}"?',
              ),
            ) ??
            false;

        if (!confirm) return;

        final selected = await FilePicker.getDirectoryPath(
          dialogTitle: "Select destination directory",
        );

        if (selected == null) return;

        final target = selected + Platform.pathSeparator + widget.repo.name;

        // Move the folder
        await Directory(widget.path).rename(target);

        await RepoPathStore.remove(widget.path);
        await RepoPathStore.add(target);
        if (!mounted) return;
        Navigator.of(context).pop();
      },
      style: ButtonStyle(
        backgroundColor: WidgetStateProperty.all(Colors.orangeAccent),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.move_up),
          SizedBox(width: 8),
          Text("Move ${widget.repo.name}"),
        ],
      ),
    );
  }

  Widget buildRemoteEdit(BuildContext context) {
    return FutureBuilder(
      future: loadSettings(repoPath: widget.path),
      builder: (context, snapshot) {
        if (snapshot.connectionState == ConnectionState.waiting) {
          return CircularProgressIndicator();
        }

        final current = snapshot.data?.remote ?? '';
        final launchParams = snapshot.data?.launchParams ?? <String>[];

        return Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _RemoteEditor(initialUrl: current, repoPath: widget.path),
            SizedBox(height: 16),
            _LaunchParamsEditor(
              initialParams: launchParams,
              repoPath: widget.path,
            ),
          ],
        );
      },
    );
  }
}

class _LaunchParamsEditor extends StatefulWidget {
  const _LaunchParamsEditor({
    required this.initialParams,
    required this.repoPath,
  });

  final List<String> initialParams;
  final String repoPath;

  @override
  State<_LaunchParamsEditor> createState() => _LaunchParamsEditorState();
}

class _LaunchParamsEditorState extends State<_LaunchParamsEditor> {
  late final TextEditingController _controller;
  Timer? _saveTimer;
  bool _isSaving = false;
  bool _saveRequested = false;

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController(text: widget.initialParams.join('\n'));
    _controller.addListener(_onChanged);
  }

  @override
  void dispose() {
    _saveTimer?.cancel();
    _controller.removeListener(_onChanged);
    _controller.dispose();
    super.dispose();
  }

  void _onChanged() {
    _saveTimer?.cancel();
    _saveTimer = Timer(const Duration(milliseconds: 300), _saveParams);
  }

  Future<void> _saveParams() async {
    if (_isSaving) {
      _saveRequested = true;
      return;
    }

    setState(() => _isSaving = true);
    try {
      final params = _controller.text
          .split('\n')
          .map((param) => param.trim())
          .where((param) => param.isNotEmpty)
          .toList();

      final current = await loadSettings(repoPath: widget.repoPath);
      await saveSettings(
        repoPath: widget.repoPath,
        setting: FlutterRepoUserSettings(
          remote: current.remote,
          localPacks: current.localPacks,
          launchParams: params,
        ),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Failed to save launch params: $e')),
      );
    } finally {
      if (mounted) {
        setState(() => _isSaving = false);
        if (_saveRequested) {
          _saveRequested = false;
          _saveParams();
        }
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Text(
              'Global Launch Parameters:',
              style: TextStyle(fontWeight: FontWeight.bold, fontSize: 18),
            ),
            if (_isSaving) ...[
              SizedBox(width: 8),
              SizedBox(
                width: 16,
                height: 16,
                child: CircularProgressIndicator(strokeWidth: 2),
              ),
            ],
          ],
        ),
        SizedBox(height: 4),
        Text(
          'Enter each parameter on a new line.',
          style: theme.textTheme.bodySmall,
        ),
        SizedBox(height: 8),
        TextField(
          controller: _controller,
          maxLines: 6,
          minLines: 3,
          textAlignVertical: TextAlignVertical.top,
          decoration: const InputDecoration(
            border: OutlineInputBorder(),
            hintText: 'Not set',
          ),
        ),
      ],
    );
  }
}

class _RemoteEditor extends StatefulWidget {
  const _RemoteEditor({required this.initialUrl, required this.repoPath});

  final String initialUrl;
  final String repoPath;

  @override
  State<_RemoteEditor> createState() => _RemoteEditorState();
}

class _RemoteEditorState extends State<_RemoteEditor> {
  late TextEditingController _controller;
  late String _initial;
  bool _editing = false;
  bool _isValid = true;
  bool _isSaving = false;
  String? _error;
  bool _saveFailed = false;

  @override
  void initState() {
    super.initState();
    _initial = widget.initialUrl;
    _controller = TextEditingController(text: _initial);
    _controller.addListener(_onChanged);
  }

  @override
  void dispose() {
    _controller.removeListener(_onChanged);
    _controller.dispose();
    super.dispose();
  }

  void _onChanged() {
    final text = _controller.text.trim();
    final valid = _validateUrl(text);
    setState(() {
      _isValid = valid;
      // clear error when user types
      _error = null;
      _saveFailed = false;
    });
  }

  bool _validateUrl(String url) {
    if (url.isEmpty) return false;
    final uri = Uri.tryParse(url);
    if (uri == null) return false;
    if (!(uri.hasScheme && (uri.scheme == 'http' || uri.scheme == 'https'))) {
      return false;
    }
    if (uri.host.isEmpty) return false;
    return true;
  }

  Future<void> _save() async {
    final newUrl = _controller.text.trim();
    if (!_validateUrl(newUrl)) {
      setState(() {
        _error = 'URL is not valid';
      });
      return;
    }

    if (newUrl == _initial) {
      // nothing changed
      setState(() {
        _editing = false;
      });
      return;
    }

    setState(() {
      _isSaving = true;
      _error = null;
    });

    try {
      // saveSettings replaces the whole settings object, so every field other
      // than the edited one has to be carried over or it is wiped -- local packs
      // in particular exist nowhere else. Re-read instead of trusting a snapshot
      // taken when the dialog opened.
      final current = await loadSettings(repoPath: widget.repoPath);
      await saveSettings(
        repoPath: widget.repoPath,
        setting: FlutterRepoUserSettings(
          remote: newUrl,
          localPacks: current.localPacks,
          launchParams: current.launchParams,
        ),
      );
      setState(() {
        _initial = newUrl;
        _editing = false;
        _saveFailed = false;
      });
    } catch (e) {
      setState(() {
        _error = 'Failed to save: ${e.toString()}';
        _saveFailed = true;
      });
    } finally {
      if (mounted) {
        setState(() {
          _isSaving = false;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final changed = _controller.text.trim() != _initial;
    final canSave = !_isSaving && _isValid && changed && !_saveFailed;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          'Remote URL:',
          style: TextStyle(fontWeight: FontWeight.bold, fontSize: 18),
        ),
        Row(
          children: [
            Expanded(
              child: TextField(
                controller: _controller,
                readOnly: !_editing || _isSaving,
                style: TextStyle(fontSize: 16),
                decoration: InputDecoration(
                  hintText: 'Not set',
                  hintStyle: TextStyle(fontSize: 16, color: Colors.grey),
                  errorText: _isValid ? null : 'Invalid URL',
                ),
              ),
            ),
            SizedBox(width: 8),
            if (!_editing) ...[
              IconButton(
                icon: Icon(Icons.edit),
                onPressed: () {
                  setState(() {
                    _editing = true;
                    _error = null;
                  });
                },
              ),
            ] else ...[
              IconButton(
                icon: _isSaving
                    ? SizedBox(
                        width: 20,
                        height: 20,
                        child: CircularProgressIndicator(strokeWidth: 2),
                      )
                    : Icon(Icons.check),
                onPressed: canSave ? _save : null,
                tooltip: 'Save',
              ),
              IconButton(
                icon: Icon(Icons.close),
                onPressed: _isSaving
                    ? null
                    : () {
                        setState(() {
                          _controller.text = _initial;
                          _editing = false;
                          _error = null;
                        });
                      },
                tooltip: 'Cancel',
              ),
            ],
          ],
        ),
        if (_error != null) ...[
          SizedBox(height: 8),
          Text(_error!, style: TextStyle(color: Colors.redAccent)),
        ],
      ],
    );
  }
}
