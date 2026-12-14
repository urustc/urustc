// SPDX-License-Identifier: Apache-2.0

//! Allocation-observed tests of the unique-key hash map, the string insertion
//! and resize-and-overwrite operations, and the file-read failure. Each check
//! compares the exact sequence of global-allocator requests, refusals and
//! releases, written "+size/align", "!size/align" and "-size/align".
mod file;
mod lowir_names;
mod map;
mod recorder;
mod string;
