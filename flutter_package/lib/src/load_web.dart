// ignore_for_file: avoid_web_libraries_in_flutter

import 'dart:async';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';
import 'package:web/web.dart';

String? jsLibPath;

void setJsLibPath(String path) {
  jsLibPath = path;
}

bool wasAlreadyLoaded = false;
final rinfBindingsObject = globalContext['rinfBindings'] as JSObject;
final wasmBindingsObject = globalContext['wasmBindings'] as JSObject;

bool get isExtensionContext {
  final protocol = window.location.protocol;
  return protocol.startsWith('chrome-extension') ||
         protocol.startsWith('moz-extension') ||
         protocol.startsWith('safari-web-extension');
}

Future<void> loadJsFile() async {
  // On hot restart, rinfBindings is already defined
  wasAlreadyLoaded = globalContext.hasProperty('rinfBindings'.toJS).toDart;

  if (wasAlreadyLoaded) {
    return;
  }

  globalContext['rinfBindings'] = JSObject();

  final loadCompleter = Completer<void>();
  rinfBindingsObject['completeRinfLoad'] = (() {
    loadCompleter.complete();
  }).toJS;

  // Handle Flutter apps in subdirectories
  final baseHref = Uri.base;
  final path = jsLibPath ?? 'pkg/hub.js';
  final fullUrl = baseHref.resolve(path);

  final scriptElement = HTMLScriptElement();
  scriptElement.type = 'module';

  if (isExtensionContext) {
    final loaderPath = fullUrl.toString().replaceAll('.js', '_loader.js');
    scriptElement.src = loaderPath;

    scriptElement.onerror = ((event) {
      print('[Rinf] Failed to load WASM loader: $loaderPath');
      print('[Rinf] Generate with: rinf wasm --target extension');
    }).toJS;
  } else {
    scriptElement.innerHTML =
        '''
import init, * as wasmBindings from "$fullUrl";
globalThis.wasmBindings = wasmBindings;
await init();
rinfBindings.completeRinfLoad();
delete rinfBindings.completeRinfLoad;
'''
            .toJS;
  }

  document.head!.append(scriptElement);
  await loadCompleter.future;
}
