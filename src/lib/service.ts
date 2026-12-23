/*
 *   Copyright (c) 2026-2027. caoccao.com Sam Cao
 *   All rights reserved.

 *   Licensed under the Apache License, Version 2.0 (the "License");
 *   you may not use this file except in compliance with the License.
 *   You may obtain a copy of the License at

 *   http://www.apache.org/licenses/LICENSE-2.0

 *   Unless required by applicable law or agreed to in writing, software
 *   distributed under the License is distributed on an "AS IS" BASIS,
 *   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 *   See the License for the specific language governing permissions and
 *   limitations under the License.
 */

import { invoke } from "@tauri-apps/api/core";
import * as Protocol from "./protocol";

export async function getAbout(): Promise<Protocol.About> {
  return await invoke<Protocol.About>("get_about");
}

export async function getConfig(): Promise<Protocol.Config> {
  return await invoke<Protocol.Config>("get_config");
}

export async function setConfig(config: Protocol.Config): Promise<Protocol.Config> {
  return await invoke<Protocol.Config>("set_config", { config });
}

export async function getUpdateResult(): Promise<Protocol.UpdateCheckResult | null> {
  return await invoke<Protocol.UpdateCheckResult | null>("get_update_result");
}

export async function skipVersion(version: string): Promise<void> {
  return await invoke<void>("skip_version", { version });
}

export async function getLaunchArgs(): Promise<string[]> {
  return await invoke<string[]>("get_launch_args");
}

export async function scanDisc(path: string): Promise<Protocol.DiscInfo> {
  return await invoke<Protocol.DiscInfo>("scan_disc", { path });
}

export async function closeDisc(path: string): Promise<void> {
  return await invoke<void>("close_disc", { path });
}

export async function startFullScan(path: string): Promise<void> {
  return await invoke<void>("start_full_scan", { path });
}

export async function cancelFullScan(): Promise<void> {
  return await invoke<void>("cancel_full_scan");
}

export async function getScanProgress(): Promise<Protocol.ScanProgress> {
  return await invoke<Protocol.ScanProgress>("get_scan_progress");
}

export async function writeTextFile(file: string, text: string): Promise<void> {
  return await invoke<void>("write_text_file", { file, text });
}

export async function writeBinaryFile(file: string, bytes: number[]): Promise<void> {
  return await invoke<void>("write_binary_file", { file, bytes });
}

export async function checkOutputPathWritable(path: string): Promise<boolean> {
  return await invoke<boolean>("check_output_path_writable", { path });
}

export async function outputPathExists(path: string): Promise<boolean> {
  return await invoke<boolean>("output_path_exists", { path });
}

export async function isMkvtoolnixFound(
  path: string,
  checkRunning: boolean = false
): Promise<Protocol.MkvToolNixStatus> {
  return await invoke<Protocol.MkvToolNixStatus>("is_mkvtoolnix_found", {
    path,
    checkRunning,
  });
}

export async function openPlaylistInMkvToolNixGui(
  discPath: string,
  playlistName: string,
  toPath: string | null = null
): Promise<void> {
  return await invoke<void>("open_playlist_in_mkvtoolnix_gui", {
    discPath,
    playlistName,
    toPath,
  });
}

export async function openStreamFileInMkvToolNixGui(
  discPath: string,
  streamName: string,
  toPath: string | null = null
): Promise<void> {
  return await invoke<void>("open_stream_file_in_mkvtoolnix_gui", {
    discPath,
    streamName,
    toPath,
  });
}

export async function isBetterMediaInfoFound(
  path: string,
  checkRunning: boolean = false
): Promise<Protocol.BetterMediaInfoStatus> {
  return await invoke<Protocol.BetterMediaInfoStatus>("is_bettermediainfo_found", {
    path,
    checkRunning,
  });
}

export async function openPlaylistInBetterMediaInfo(
  discPath: string,
  playlistName: string
): Promise<void> {
  return await invoke<void>("open_playlist_in_bettermediainfo", {
    discPath,
    playlistName,
  });
}

export async function openStreamFileInBetterMediaInfo(
  discPath: string,
  streamName: string
): Promise<void> {
  return await invoke<void>("open_stream_file_in_bettermediainfo", {
    discPath,
    streamName,
  });
}

export async function isMpcHcFound(
  path: string,
  checkRunning: boolean = false
): Promise<Protocol.MpcHcStatus> {
  return await invoke<Protocol.MpcHcStatus>("is_mpchc_found", {
    path,
    checkRunning,
  });
}

export async function openPlaylistInMpcHc(
  discPath: string,
  playlistName: string
): Promise<void> {
  return await invoke<void>("open_playlist_in_mpchc", {
    discPath,
    playlistName,
  });
}

export async function openStreamFileInMpcHc(
  discPath: string,
  streamName: string
): Promise<void> {
  return await invoke<void>("open_stream_file_in_mpchc", {
    discPath,
    streamName,
  });
}
