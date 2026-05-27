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

/// Log whether the explicit dev-only split registry bypass is enabled.
///
/// Production replay validates split registry roots against ledger state.
/// Synthetic local roots are accepted only when this process is started with
/// `MIDNIGHT_SPLIT_REGISTRY_DEV_ACCEPT_ALL=1`.
pub fn install_local_registry_root_checker() {
    if std::env::var("MIDNIGHT_SPLIT_REGISTRY_DEV_ACCEPT_ALL").as_deref() == Ok("1") {
        log::warn!(
            "MIDNIGHT_SPLIT_REGISTRY_DEV_ACCEPT_ALL=1: synthetic split registry roots are accepted by ledger admission"
        );
    }
}
