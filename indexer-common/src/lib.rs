// This file is part of midnight-indexer.
// Copyright (C) Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
// http://www.apache.org/licenses/LICENSE-2.0
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#![allow(clippy::zero_prefixed_literal)]
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod cipher;
pub mod config;
pub mod domain;
pub mod error;
pub mod infra;
pub mod stream;
pub mod telemetry;

/// Solution A: install a permissive (demo) registry-root checker for the
/// patched zswap admission path. The indexer replays every block through
/// the same `well_formed` verifier the node uses; without a checker
/// installed the patched zswap fails closed on every v4 split bundle —
/// the chain-indexer task then exits with
/// "split Zswap input proof bundle is malformed" and the indexer dies.
///
/// For local-dev / preview-style e2e where the wallet-registry contract
/// has not been deployed on-chain yet (the address file is a placeholder)
/// the permissive checker is the right behaviour — it matches the
/// proof-server's and node's `install_registry_root_checker_for_demo`.
/// Production deployments should swap this for a checker that reads the
/// deployed registry from `LedgerState`.
pub fn install_registry_root_checker_for_demo() {
    use midnight_zswap_v8::verify::install_registry_root_checker;
    install_registry_root_checker(Box::new(|_root| true));
}
