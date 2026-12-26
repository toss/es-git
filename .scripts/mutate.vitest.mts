import { defineConfig, mergeConfig } from 'vitest/config';
import config from '../vitest.config.mts';

const addon = process.env.ES_GIT_MUTATE_ADDON;
if (addon == null) {
  throw new Error('ES_GIT_MUTATE_ADDON is not set');
}

export default mergeConfig(
  config,
  defineConfig({
    test: {
      // Only for the tests and their child processes. The bundler of vitest is a napi-rs addon that reads it as well.
      env: { NAPI_RS_NATIVE_LIBRARY_PATH: addon },
    },
  })
);
