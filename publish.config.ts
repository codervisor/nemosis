/**
 * Publish configuration for nemosis
 *
 * Drives the cross-platform npm publish pipeline for Rust binaries.
 */
import type { PublishConfig } from './scripts/types';

export default {
  scope: '@nemosis',

  binaries: [
    { name: 'nemosis', scope: 'cli', cargoPackage: 'nemosis-cli' },
  ],

  platforms: ['darwin-x64', 'darwin-arm64', 'linux-x64', 'windows-x64'],

  mainPackages: [
    { path: 'packages/cli', name: '@nemosis/cli' },
  ],

  cargoWorkspace: 'Cargo.toml',

  repositoryUrl: 'https://github.com/codervisor/nemosis',
} satisfies PublishConfig;
