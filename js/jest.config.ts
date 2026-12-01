import type {Config} from 'jest';

const ESM_ONLY_DEPENDENCIES = ['@nanopub/nanopub-testsuite-connector-js'];

const config: Config = {
  preset: 'ts-jest/presets/js-with-ts',
  verbose: true,
  transformIgnorePatterns: [`/node_modules/(?!(${ESM_ONLY_DEPENDENCIES.join('|')})/)`],
};

export default config;
