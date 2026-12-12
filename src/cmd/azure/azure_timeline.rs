// SPDX-License-Identifier: RPL-1.5
//
// Unless explicitly acquired and licensed from Licensor under another license, the contents of
// this file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent
// versions as allowed by the RPL, and You may not copy or use this file in either source code
// or executable form, except in compliance with the terms and conditions of the RPL.
//
// All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT
// WARRANTY OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH
// WARRANTIES, INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language
// governing rights and limitations under the RPL.

use crate::core::log_source::LogSource;
use crate::core::timeline::make_timeline;
use crate::core::util::error_msg;
use crate::option::cli::{CommonOptions, TimelineOptions};
use std::path::Path;

pub fn azure_timeline(options: &TimelineOptions, common_opt: &CommonOptions) {
    let log = LogSource::Azure;
    let profile_path = log.profile_path();
    if !Path::new(profile_path).exists() {
        error_msg(
            common_opt.no_color,
            &format!("Profile file does not exist: {profile_path:?}"),
        );
        return;
    }
    make_timeline(options, common_opt, log);
}
