/*
* Copyright (c) 2026-2027. caoccao.com Sam Cao
* All rights reserved.

* Licensed under the Apache License, Version 2.0 (the "License");
* you may not use this file except in compliance with the License.
* You may obtain a copy of the License at

* http://www.apache.org/licenses/LICENSE-2.0

* Unless required by applicable law or agreed to in writing, software
* distributed under the License is distributed on an "AS IS" BASIS,
* WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
* See the License for the specific language governing permissions and
* limitations under the License.
*/

/*
 * Faithful port of TSCodecHEVC.cs.
 */

#![allow(clippy::too_many_arguments)]

use super::stream_buffer::TSStreamBuffer;
use crate::protocol::TSStreamInfo;

#[derive(Debug, Clone, Default)]
pub struct VideoParamSet {
  pub vps_max_sub_layers: u16,
}

#[derive(Debug, Clone, Default)]
pub struct XXL {
  /// Buffering-period SEI contains one delay pair per coded picture buffer.
  pub cpb_count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct XXLCommon {
  pub sub_pic_hrd_params_present_flag: bool,
  pub dpb_output_delay_du_length_minus1: u16,
  pub initial_cpb_removal_delay_length_minus1: u16,
  pub au_cpb_removal_delay_length_minus1: u16,
  pub dpb_output_delay_length_minus1: u16,
}

#[derive(Debug, Clone, Default)]
pub struct VUIParameters {
  pub nal: Option<XXL>,
  pub vcl: Option<XXL>,
  pub xxl_common: Option<XXLCommon>,
  pub video_full_range_flag: u8,
  pub colour_primaries: u8,
  pub transfer_characteristics: u8,
  pub matrix_coefficients: u8,
  pub video_signal_type_present_flag: bool,
  pub frame_field_info_present_flag: bool,
  pub colour_description_present_flag: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SeqParameterSet {
  pub vui_parameters: VUIParameters,
  pub profile_space: u32,
  pub tier_flag: bool,
  pub profile_idc: u32,
  pub level_idc: u32,
  pub chroma_format_idc: u8,
  pub bit_depth_luma_minus8: u8,
  pub bit_depth_chroma_minus8: u8,
  pub general_progressive_source_flag: bool,
  pub general_interlaced_source_flag: bool,
  pub valid: bool,
}

impl SeqParameterSet {
  pub fn nal_hrd_bp_present_flag(&self) -> bool {
    self.vui_parameters.nal.is_some()
  }
  pub fn vcl_hrd_pb_present_flag(&self) -> bool {
    self.vui_parameters.vcl.is_some()
  }
  pub fn cpb_dpb_delays_present_flag(&self) -> bool {
    self.vui_parameters.xxl_common.is_some()
  }
}

#[derive(Debug, Clone, Default)]
pub struct PicParameterSet {
  pub num_extra_slice_header_bits: u8,
  pub dependent_slice_segments_enabled_flag: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ExtendedDataSet {
  pub video_param_sets: Vec<VideoParamSet>,
  pub seq_parameter_sets: Vec<SeqParameterSet>,
  pub pic_parameter_sets: Vec<PicParameterSet>,
  pub mastering_display_color_primaries: String,
  pub mastering_display_luminance: String,
  pub maximum_content_light_level: u32,
  pub maximum_frame_average_light_level: u32,
  pub light_level_available: bool,
  pub extended_format_info: Vec<String>,
  pub preferred_transfer_characteristics: u8,
  pub is_hdr10_plus: bool,
}

impl ExtendedDataSet {
  pub fn new() -> Self {
    Self {
      preferred_transfer_characteristics: 2,
      ..Default::default()
    }
  }
}

struct MasteringMetadata2086 {
  primaries: [u16; 8],
  luminance: [u32; 2],
}

impl MasteringMetadata2086 {
  fn new() -> Self {
    Self {
      primaries: [0; 8],
      luminance: [0; 2],
    }
  }
}

struct MasteringDisplayColorVolumeValue {
  code: u8,
  values: [u16; 8],
}

const MASTERING_DISPLAY_COLOR_VOLUME_VALUES: [MasteringDisplayColorVolumeValue; 4] = [
  MasteringDisplayColorVolumeValue {
    code: 1,
    values: [15000, 30000, 7500, 3000, 32000, 16500, 15635, 16450],
  },
  MasteringDisplayColorVolumeValue {
    code: 9,
    values: [8500, 39850, 6550, 2300, 35400, 14600, 15635, 16450],
  },
  MasteringDisplayColorVolumeValue {
    code: 11,
    values: [13250, 34500, 7500, 3000, 34000, 16000, 15700, 17550],
  },
  MasteringDisplayColorVolumeValue {
    code: 12,
    values: [13250, 34500, 7500, 3000, 34000, 16000, 15635, 16450],
  },
];

fn colour_primaries(c: u8) -> &'static str {
  match c {
    1 => "BT.709",
    4 => "BT.470 System M",
    5 => "BT.601 PAL",
    6 => "BT.601 NTSC",
    7 => "SMPTE 240M",
    8 => "Generic film",
    9 => "BT.2020",
    10 => "XYZ",
    11 => "DCI P3",
    12 => "Display P3",
    22 => "EBU Tech 3213",
    _ => "",
  }
}

fn transfer_characteristics(c: u8) -> &'static str {
  match c {
    1 => "BT.709",
    4 => "BT.470 System M",
    5 => "BT.470 System B/G",
    6 => "BT.601",
    7 => "SMPTE 240M",
    8 => "Linear",
    9 => "Logarithmic (100:1)",
    10 => "Logarithmic (316.22777:1)",
    11 => "xvYCC",
    12 => "BT.1361",
    13 => "sRGB/sYCC",
    14 => "BT.2020 (10-bit)",
    15 => "BT.2020 (12-bit)",
    16 => "PQ",
    17 => "SMPTE 428M",
    18 => "HLG",
    _ => "",
  }
}

fn matrix_coefficients(c: u8) -> &'static str {
  match c {
    0 => "Identity",
    1 => "BT.709",
    4 => "FCC 73.682",
    5 => "BT.470 System B/G",
    6 => "BT.601",
    7 => "SMPTE 240M",
    8 => "YCgCo",
    9 => "BT.2020 non-constant",
    10 => "BT.2020 constant",
    11 => "Y'D'zD'x",
    12 => "Chromaticity-derived non-constant",
    13 => "Chromaticity-derived constant",
    14 => "ICtCp",
    _ => "",
  }
}

/// Per-PID HEVC parser state that must persist across PES payloads. BDInfo
/// keeps the accumulated parameter sets (and HDR10+ flag) in the stream's
/// `ExtendedData`, so a VPS in one PES and an SPS in a later PES still resolve.
/// We mirror that by carrying this between `scan` calls via `CodecScanState`.
pub struct PersistentHevc {
  pub extended: ExtendedDataSet,
  pub is_hdr10_plus: bool,
}

impl Default for PersistentHevc {
  fn default() -> Self {
    Self {
      extended: ExtendedDataSet::new(),
      is_hdr10_plus: false,
    }
  }
}

struct State {
  is_initialized: bool,
  profile_space: u32,
  tier_flag: bool,
  profile_idc: u32,
  level_idc: u32,
  general_progressive_source_flag: bool,
  general_interlaced_source_flag: bool,
  extended: ExtendedDataSet,
  is_hdr10_plus: bool,
  chroma_sample_loc_type_top_field: u32,
  chroma_sample_loc_type_bottom_field: u32,
  extended_diagnostics: bool,
}

pub fn scan(
  stream: &mut TSStreamInfo,
  buffer: &mut TSStreamBuffer,
  extended_diagnostics: bool,
  persistent: &mut PersistentHevc,
) {
  let mut st = State {
    is_initialized: stream.is_initialized,
    profile_space: 0,
    tier_flag: false,
    profile_idc: 0,
    level_idc: 0,
    general_progressive_source_flag: false,
    general_interlaced_source_flag: false,
    // Carry forward parameter sets parsed from earlier PES payloads.
    extended: std::mem::take(&mut persistent.extended),
    is_hdr10_plus: persistent.is_hdr10_plus,
    chroma_sample_loc_type_top_field: 0,
    chroma_sample_loc_type_bottom_field: 0,
    extended_diagnostics,
  };

  let mut frame_type_read = false;

  loop {
    if buffer.position() + 3 >= buffer.len() {
      break;
    }
    if st.is_initialized && frame_type_read {
      break;
    }

    let mut sync_byte_found = false;
    loop {
      let stream_pos = buffer.position() as i64;
      if buffer.position() + 4 > buffer.len() {
        break;
      }
      if buffer.read_byte_default() == 0
        && buffer.read_byte_default() == 0
        && buffer.read_byte_default() == 0
        && buffer.read_byte_default() == 1
      {
        sync_byte_found = true;
        break;
      }
      buffer.bs_skip_bytes_default((stream_pos - buffer.position() as i64) as i32);
      if buffer.position() + 3 > buffer.len() {
        break;
      }
      if buffer.read_byte_default() == 0 && buffer.read_byte_default() == 0 && buffer.read_byte_default() == 1 {
        sync_byte_found = true;
        break;
      }
      buffer.bs_skip_bytes_default((stream_pos - buffer.position() as i64 + 1) as i32);
      if buffer.position() + 3 >= buffer.len() || (st.is_initialized && frame_type_read) {
        break;
      }
    }

    if buffer.position() < buffer.len() && sync_byte_found {
      let last_stream_pos = buffer.position() as i64;
      buffer.bs_skip_bits(1, true);
      let nal_unit_type = buffer.read_bits2(6, true) as i64;
      buffer.bs_skip_bits(9, true);

      match nal_unit_type {
        0..=9 | 16..=21 => {
          let r = slice_segment_layer(buffer, nal_unit_type, &st);
          if r {
            frame_type_read = true;
          }
        }
        32 => video_parameter_set(buffer, &mut st),
        33 => seq_parameter_set(buffer, &mut st),
        34 => pic_parameter_set(buffer, &mut st),
        35 => access_unit_delimiter(buffer),
        39 | 40 => sei(buffer, &mut st),
        _ => {}
      }

      buffer.bs_skip_next_byte();
      buffer.bs_skip_bytes((last_stream_pos - buffer.position() as i64) as i32, true);
    }
  }

  // Apply collected SPS data to the stream.
  if !st.extended.seq_parameter_sets.is_empty() && !stream.is_initialized {
    let sps = st.extended.seq_parameter_sets[0].clone();
    if sps.profile_space == 0 {
      let profile = match sps.profile_idc {
        0 => "No profile",
        1 => "Main",
        2 => "Main 10",
        3 => "Main Still",
        _ => "",
      };
      let mut encoding = String::new();
      if sps.profile_idc > 0 {
        encoding.push_str(profile);
      }
      if sps.level_idc > 0 {
        let calc_level = sps.level_idc as f64 / 30.0;
        let dec = sps.level_idc % 10;
        let level_text = if dec >= 1 {
          format!("{:.1}", calc_level)
        } else {
          format!("{:.0}", calc_level)
        };
        encoding.push_str(&format!(" @ Level {} @ ", level_text));
        encoding.push_str(if sps.tier_flag { "High" } else { "Main" });
      }
      stream.encoding_profile = encoding;

      if sps.chroma_format_idc > 0 {
        let chroma = match sps.chroma_format_idc {
          1 => "4:2:0",
          2 => "4:2:2",
          3 => "4:4:4",
          _ => "",
        };
        if !chroma.is_empty() && st.extended_diagnostics {
          st.extended.extended_format_info.push(chroma.to_string());
        }
      }
      if sps.bit_depth_luma_minus8 == sps.bit_depth_chroma_minus8 {
        st.extended
          .extended_format_info
          .push(format!("{} bits", sps.bit_depth_luma_minus8 as u32 + 8));
      }

      if sps.bit_depth_luma_minus8 + 8 == 10
        && sps.chroma_format_idc == 1
        && sps.vui_parameters.video_signal_type_present_flag
        && sps.vui_parameters.colour_description_present_flag
        && sps.vui_parameters.colour_primaries == 9
        && sps.vui_parameters.transfer_characteristics == 16
        && (sps.vui_parameters.matrix_coefficients == 9 || sps.vui_parameters.matrix_coefficients == 10)
        && !st.extended.mastering_display_color_primaries.is_empty()
      {
        let label = if stream.pid >= 4117 {
          "Dolby Vision"
        } else if st.is_hdr10_plus {
          "HDR10+"
        } else {
          "HDR10"
        };
        st.extended.extended_format_info.push(label.to_string());
      }

      if sps.vui_parameters.video_signal_type_present_flag {
        if st.extended_diagnostics {
          st.extended
            .extended_format_info
            .push(if sps.vui_parameters.video_full_range_flag == 1 {
              "Full Range".to_string()
            } else {
              "Limited Range".to_string()
            });
        }
        if sps.vui_parameters.colour_description_present_flag {
          let cp = colour_primaries(sps.vui_parameters.colour_primaries);
          if !cp.is_empty() {
            st.extended.extended_format_info.push(cp.to_string());
          }
          if st.extended_diagnostics {
            let tc = transfer_characteristics(sps.vui_parameters.transfer_characteristics);
            if !tc.is_empty() {
              st.extended.extended_format_info.push(tc.to_string());
            }
            let mc = matrix_coefficients(sps.vui_parameters.matrix_coefficients);
            if !mc.is_empty() {
              st.extended.extended_format_info.push(mc.to_string());
            }
          }
        }
      }
    }
  }

  if st.extended_diagnostics && !stream.is_initialized {
    if !st.extended.mastering_display_color_primaries.is_empty() {
      st.extended.extended_format_info.push(format!(
        "Mastering display color primaries: {}",
        st.extended.mastering_display_color_primaries
      ));
    }
    if !st.extended.mastering_display_luminance.is_empty() {
      st.extended.extended_format_info.push(format!(
        "Mastering display luminance: {}",
        st.extended.mastering_display_luminance
      ));
    }
    if st.extended.light_level_available && st.extended.maximum_content_light_level > 0 {
      st.extended.extended_format_info.push(format!(
        "Maximum Content Light Level: {} cd / m2",
        st.extended.maximum_content_light_level
      ));
      st.extended.extended_format_info.push(format!(
        "Maximum Frame-Average Light Level: {} cd/m2",
        st.extended.maximum_frame_average_light_level
      ));
    }
  }

  stream.is_vbr = true;
  if !st.extended.seq_parameter_sets.is_empty() {
    stream.is_initialized = true;
  }
  stream.extended_format_info = st.extended.extended_format_info.clone();

  // Persist accumulated parameter sets / HDR10+ flag for the next PES payload.
  persistent.is_hdr10_plus = st.is_hdr10_plus;
  persistent.extended = st.extended;
}

fn slice_segment_layer(buffer: &mut TSStreamBuffer, nal_unit_type: i64, st: &State) -> bool {
  let _first_slice_segment_in_pic_flag = buffer.read_bool_default();
  if (16..=23).contains(&nal_unit_type) {
    let _no_output_of_prior_pics_flag = buffer.read_bool_default();
  }
  let slice_pic_parameter_set_id = buffer.read_exp(true);
  if slice_pic_parameter_set_id as usize >= st.extended.pic_parameter_sets.len() {
    return false;
  }
  if !_first_slice_segment_in_pic_flag {
    if st.extended.pic_parameter_sets[slice_pic_parameter_set_id as usize].dependent_slice_segments_enabled_flag {
      let _dependent = buffer.read_bool(true);
    }
    return false;
  }
  buffer.bs_skip_bits_default(
    st.extended.pic_parameter_sets[slice_pic_parameter_set_id as usize].num_extra_slice_header_bits as u32,
  );
  let slice_type = buffer.read_exp(true);
  matches!(slice_type, 0..=2)
}

fn video_parameter_set(buffer: &mut TSStreamBuffer, st: &mut State) {
  if st.is_initialized {
    return;
  }
  let vps_video_parameter_set_id = buffer.read_bits2(4, true) as usize;
  buffer.bs_skip_bits(8, true);
  let max_sub_layers = buffer.read_bits2(3, true) as u32;
  buffer.bs_skip_bits(17, true);

  profile_tier_level(buffer, max_sub_layers, st);

  let temp_b = buffer.read_bool(true);
  let from = if temp_b { 0 } else { max_sub_layers };
  for _ in from..=max_sub_layers {
    buffer.skip_exp_multi(3, true);
  }
  let vps_max_layer_id = buffer.read_bits2(6, true) as u32;
  let vps_num_layer_sets_minus1 = buffer.read_exp(true);

  for _layer_set_pos in 1..=vps_num_layer_sets_minus1 {
    for _ in 0..=vps_max_layer_id {
      buffer.bs_skip_bits(1, true);
    }
  }

  let vps_timing_info_present_flag = buffer.read_bool(true);
  if vps_timing_info_present_flag {
    buffer.bs_skip_bits(64, true);
    let vps_poc_proportional_to_timing_flag = buffer.read_bool(true);
    if !vps_poc_proportional_to_timing_flag {
      buffer.skip_exp(true);
    }
    let mut vps_num_hrd_parameters = buffer.read_exp(true);
    if vps_num_hrd_parameters > 1024 {
      vps_num_hrd_parameters = 0;
    }
    for hrd_pos in 0..vps_num_hrd_parameters {
      let mut xxl_common: Option<XXLCommon> = None;
      let mut nal: Option<XXL> = None;
      let mut vcl: Option<XXL> = None;
      buffer.skip_exp(true);
      let cprms_present_flag = hrd_pos == 0 || buffer.read_bool(true);
      hrd_parameters(
        buffer,
        cprms_present_flag,
        vps_num_layer_sets_minus1,
        &mut xxl_common,
        &mut nal,
        &mut vcl,
      );
    }
  }
  buffer.bs_skip_bits(1, true);

  if vps_video_parameter_set_id >= st.extended.video_param_sets.len() {
    let extra = vps_video_parameter_set_id + 1 - st.extended.video_param_sets.len();
    for _ in 0..extra {
      st.extended
        .video_param_sets
        .push(VideoParamSet { vps_max_sub_layers: 0 });
    }
  }
  st.extended.video_param_sets[vps_video_parameter_set_id] = VideoParamSet {
    vps_max_sub_layers: vps_num_layer_sets_minus1 as u16,
  };
}

fn seq_parameter_set(buffer: &mut TSStreamBuffer, st: &mut State) {
  if st.is_initialized {
    return;
  }
  let video_parameter_set_id = buffer.read_bits2(4, true) as usize;
  if video_parameter_set_id >= st.extended.video_param_sets.len() {
    return;
  }
  let video_param_set_item = st.extended.video_param_sets[video_parameter_set_id].clone();

  let max_sub_layers_minus1 = buffer.read_bits2(3, true) as u32;
  buffer.bs_skip_bits(1, true);
  profile_tier_level(buffer, max_sub_layers_minus1, st);

  let sps_seq_parameter_set_id = buffer.read_exp(true);
  let chroma_format_idc = buffer.read_exp(true);
  if chroma_format_idc >= 4 {
    return;
  }
  if chroma_format_idc == 3 {
    buffer.read_bool(true); // separate_colour_plane_flag
  }
  // Display dimensions come from MPLS. Consume the SPS dimensions and crop offsets.
  buffer.read_exp(true); // pic_width_in_luma_samples
  buffer.read_exp(true); // pic_height_in_luma_samples
  if buffer.read_bool(true) {
    for _ in 0..4 {
      buffer.read_exp(true);
    }
  }

  let bit_depth_luma_minus8 = buffer.read_exp(true);
  if bit_depth_luma_minus8 > 6 {
    return;
  }
  let bit_depth_chroma_minus8 = buffer.read_exp(true);
  if bit_depth_chroma_minus8 > 6 {
    return;
  }
  let log2_max_pic_order_cnt_lsb_minus4 = buffer.read_exp(true);
  if log2_max_pic_order_cnt_lsb_minus4 > 12 {
    return;
  }
  let sps_sub_layer_ordering_info_present_flag = buffer.read_bool(true);
  let from = if sps_sub_layer_ordering_info_present_flag {
    0
  } else {
    max_sub_layers_minus1
  };
  for _ in from..=max_sub_layers_minus1 {
    buffer.skip_exp_multi(3, true);
  }
  buffer.skip_exp_multi(6, true);

  if buffer.read_bool(true) {
    if buffer.read_bool(true) {
      scaling_list_data(buffer);
    }
  }

  buffer.bs_skip_bits(2, true);
  if buffer.read_bool(true) {
    buffer.bs_skip_bits(8, true);
    for _ in 0..2 {
      buffer.skip_exp(true);
    }
    buffer.bs_skip_bits(1, true);
  }
  let num_short_term_ref_pic_sets = buffer.read_exp(true);
  short_term_ref_pic_sets(buffer, num_short_term_ref_pic_sets);

  if buffer.read_bool(true) {
    let num_long_term_ref_pics_sps = buffer.read_exp(true);
    for _ in 0..num_long_term_ref_pics_sps {
      buffer.bs_skip_bits(log2_max_pic_order_cnt_lsb_minus4 + 4, true);
      buffer.bs_skip_bits(1, true);
    }
  }
  buffer.bs_skip_bits(2, true);

  let mut vui = VUIParameters::default();
  if buffer.read_bool(true) {
    vui_parameters(buffer, &video_param_set_item, &mut vui, st);
  }

  let new_sps = SeqParameterSet {
    vui_parameters: vui,
    profile_space: st.profile_space,
    tier_flag: st.tier_flag,
    profile_idc: st.profile_idc,
    level_idc: st.level_idc,
    chroma_format_idc: chroma_format_idc as u8,
    bit_depth_luma_minus8: bit_depth_luma_minus8 as u8,
    bit_depth_chroma_minus8: bit_depth_chroma_minus8 as u8,
    general_progressive_source_flag: st.general_progressive_source_flag,
    general_interlaced_source_flag: st.general_interlaced_source_flag,
    valid: true,
  };

  let id = sps_seq_parameter_set_id as usize;
  if id >= st.extended.seq_parameter_sets.len() {
    let extra = id + 1 - st.extended.seq_parameter_sets.len();
    for _ in 0..extra {
      st.extended.seq_parameter_sets.push(SeqParameterSet::default());
    }
  }
  st.extended.seq_parameter_sets[id] = new_sps;
}

fn pic_parameter_set(buffer: &mut TSStreamBuffer, st: &mut State) {
  if st.is_initialized {
    return;
  }
  let pps_pic_parameter_set_id = buffer.read_exp(true);
  if pps_pic_parameter_set_id >= 64 {
    return;
  }
  let pps_seq_parameter_set_id = buffer.read_exp(true);
  if pps_seq_parameter_set_id >= 16 {
    return;
  }
  if (pps_seq_parameter_set_id as usize) >= st.extended.seq_parameter_sets.len()
    || !st.extended.seq_parameter_sets[pps_seq_parameter_set_id as usize].valid
  {
    return;
  }

  let dependent_slice_segments_enabled_flag = buffer.read_bool(true);
  buffer.bs_skip_bits(1, true);
  let num_extra_slice_header_bits = buffer.read_bits2(3, true) as u8;
  buffer.bs_skip_bits(2, true);
  buffer.read_exp(true); // num_ref_idx_l0_default_active_minus1
  buffer.read_exp(true); // num_ref_idx_l1_default_active_minus1
  buffer.skip_exp(true);
  buffer.bs_skip_bits(2, true);
  if buffer.read_bool(true) {
    buffer.skip_exp(true);
  }
  for _ in 0..2 {
    buffer.skip_exp(true);
  }
  buffer.bs_skip_bits(4, true);
  let tiles_enabled_flag = buffer.read_bool(true);
  buffer.bs_skip_bits(1, true);
  if tiles_enabled_flag {
    let num_tile_columns_minus1 = buffer.read_exp(true);
    let num_tile_rows_minus1 = buffer.read_exp(true);
    let uniform_spacing_flag = buffer.read_bool(true);
    if !uniform_spacing_flag {
      for _ in 0..num_tile_columns_minus1 {
        buffer.skip_exp(true);
      }
      for _ in 0..num_tile_rows_minus1 {
        buffer.skip_exp(true);
      }
    }
    buffer.bs_skip_bits(1, true);
  }
  buffer.bs_skip_bits(1, true);
  if buffer.read_bool(true) {
    buffer.bs_skip_bits(1, true);
    if !buffer.read_bool(true) {
      for _ in 0..2 {
        buffer.skip_exp(true);
      }
    }
  }
  if buffer.read_bool(true) {
    scaling_list_data(buffer);
  }
  buffer.bs_skip_bits(1, true);
  buffer.skip_exp(true);
  buffer.bs_skip_bits(1, true);
  if buffer.read_bool(true) {
    buffer.bs_skip_next_byte();
  }

  let id = pps_pic_parameter_set_id as usize;
  if id >= st.extended.pic_parameter_sets.len() {
    let extra = id + 1 - st.extended.pic_parameter_sets.len();
    for _ in 0..extra {
      st.extended.pic_parameter_sets.push(PicParameterSet::default());
    }
  }
  st.extended.pic_parameter_sets[id] = PicParameterSet {
    num_extra_slice_header_bits,
    dependent_slice_segments_enabled_flag,
  };
}

fn access_unit_delimiter(buffer: &mut TSStreamBuffer) {
  buffer.bs_skip_bits(3, true);
}

fn sei(buffer: &mut TSStreamBuffer, st: &mut State) {
  if st.is_initialized {
    return;
  }
  let element_start = buffer.position() as i64;
  let mut num_bytes;
  loop {
    let stream_pos = buffer.position() as i64;
    num_bytes = 0;
    if buffer.position() + 4 > buffer.len() {
      break;
    }
    if buffer.read_byte_default() == 0
      && buffer.read_byte_default() == 0
      && buffer.read_byte_default() == 0
      && buffer.read_byte_default() == 1
    {
      num_bytes = 4;
      break;
    }
    buffer.bs_skip_bytes_default((stream_pos - buffer.position() as i64) as i32);
    if buffer.position() + 3 > buffer.len() {
      break;
    }
    if buffer.read_byte_default() == 0 && buffer.read_byte_default() == 0 && buffer.read_byte_default() == 1 {
      num_bytes = 3;
      break;
    }
    buffer.bs_skip_bytes_default((stream_pos - buffer.position() as i64 + 1) as i32);
    if buffer.position() >= buffer.len() {
      break;
    }
  }

  let mut element_size = buffer.position() as i64 - element_start;
  buffer.bs_skip_bytes_default((-element_size) as i32);
  element_size -= num_bytes as i64 + 1;

  loop {
    if buffer.position() as i64 >= element_start + element_size {
      break;
    }
    let mut seq_parameter_set_id: u32 = u32::MAX;
    let mut payload_type: u32 = 0;
    let mut payload_size: u32 = 0;
    loop {
      let b = buffer.read_byte(true);
      payload_type += b as u32;
      if b != 0xFF {
        break;
      }
    }
    loop {
      let b = buffer.read_byte(true);
      payload_size += b as u32;
      if b != 0xFF {
        break;
      }
    }
    let saved_pos = buffer.position() as u64 + payload_size as u64;
    if saved_pos > buffer.len() as u64 {
      return;
    }
    match payload_type {
      0 => sei_buffering_period(buffer, &mut seq_parameter_set_id, payload_size, st),
      1 => sei_pic_timing(buffer, &mut seq_parameter_set_id, payload_size, st),
      6 => {
        buffer.skip_exp(true);
        buffer.bs_skip_bits(2, true);
      }
      129 => {
        buffer.bs_skip_bits(6, true);
        let num_sps_ids_minus1 = buffer.read_exp(true);
        for _ in 0..(num_sps_ids_minus1 + 1) {
          buffer.skip_exp(true);
        }
      }
      137 => sei_mastering_display(buffer, st),
      144 => {
        st.extended.maximum_content_light_level = buffer.read_bits2(16, true) as u32;
        st.extended.maximum_frame_average_light_level = buffer.read_bits2(16, true) as u32;
        st.extended.light_level_available = true;
      }
      147 => {
        st.extended.preferred_transfer_characteristics = buffer.read_bits2(8, true) as u8;
      }
      4 => sei_user_data_t35(buffer, payload_size, st),
      _ => {
        buffer.bs_skip_bytes(payload_size as i32, true);
      }
    }
    if saved_pos > buffer.position() as u64 {
      buffer.bs_skip_bytes((saved_pos - buffer.position() as u64) as i32, true);
    }
  }
}

fn sei_user_data_t35(buffer: &mut TSStreamBuffer, mut payload_size: u32, st: &mut State) {
  let country_code = buffer.read_bits2(8, true);
  let terminal_provider_code = buffer.read_bits2(16, true);
  let terminal_provider_oriented_code = buffer.read_bits2(16, true);
  let application_id = buffer.read_bits4(8, true);
  let application_version = buffer.read_bits4(8, true);
  let num_windows = buffer.read_bits4(2, true);
  buffer.bs_skip_bits(6, true);
  if country_code == 0xB5 && terminal_provider_code == 0x003C && terminal_provider_oriented_code == 0x0001 {
    if application_id == 4 && (application_version == 0 || application_version == 1) && num_windows == 1 {
      st.is_hdr10_plus = true;
      st.extended.is_hdr10_plus = true;
    }
  }
  payload_size = payload_size.saturating_sub(8);
  buffer.bs_skip_bytes(payload_size as i32, true);
}

fn sei_buffering_period(buffer: &mut TSStreamBuffer, seq_parameter_set_id: &mut u32, payload_size: u32, st: &State) {
  *seq_parameter_set_id = buffer.read_exp(true);
  if (*seq_parameter_set_id as usize) >= st.extended.seq_parameter_sets.len()
    || !st.extended.seq_parameter_sets[*seq_parameter_set_id as usize].valid
  {
    buffer.bs_skip_bits(payload_size * 8, true);
    return;
  }
  let sps = &st.extended.seq_parameter_sets[*seq_parameter_set_id as usize];
  let sub_pic_hrd_params_present_flag = false;
  let mut irap_cpb_params_present_flag = sps
    .vui_parameters
    .xxl_common
    .as_ref()
    .map(|x| x.sub_pic_hrd_params_present_flag)
    .unwrap_or(false);
  if !sub_pic_hrd_params_present_flag {
    irap_cpb_params_present_flag = buffer.read_bool(true);
  }
  let au = sps
    .vui_parameters
    .xxl_common
    .as_ref()
    .map(|x| x.au_cpb_removal_delay_length_minus1)
    .unwrap_or(23);
  let dpb = sps
    .vui_parameters
    .xxl_common
    .as_ref()
    .map(|x| x.dpb_output_delay_length_minus1)
    .unwrap_or(23);
  if irap_cpb_params_present_flag {
    buffer.bs_skip_bits(au as u32 + dpb as u32 + 2, true);
  }
  buffer.bs_skip_bits(au as u32 + 2, true);
  if sps.nal_hrd_bp_present_flag() {
    sei_buffering_period_xxl(
      buffer,
      sps.vui_parameters.xxl_common.as_ref(),
      irap_cpb_params_present_flag,
      sps.vui_parameters.nal.as_ref(),
      payload_size,
    );
  }
  if sps.vcl_hrd_pb_present_flag() {
    sei_buffering_period_xxl(
      buffer,
      sps.vui_parameters.xxl_common.as_ref(),
      irap_cpb_params_present_flag,
      sps.vui_parameters.vcl.as_ref(),
      payload_size,
    );
  }
}

fn sei_buffering_period_xxl(
  buffer: &mut TSStreamBuffer,
  xxl_common: Option<&XXLCommon>,
  irap: bool,
  xxl: Option<&XXL>,
  payload_size: u32,
) {
  let xxl_common = match xxl_common {
    Some(x) => x,
    None => {
      buffer.bs_skip_bits(payload_size * 8, true);
      return;
    }
  };
  let xxl = match xxl {
    Some(x) => x,
    None => {
      buffer.bs_skip_bits(payload_size * 8, true);
      return;
    }
  };
  for _ in 0..xxl.cpb_count {
    buffer.bs_skip_bits(xxl_common.initial_cpb_removal_delay_length_minus1 as u32 + 1, true);
    buffer.bs_skip_bits(xxl_common.initial_cpb_removal_delay_length_minus1 as u32 + 1, true);
    if xxl_common.sub_pic_hrd_params_present_flag || irap {
      buffer.bs_skip_bits(xxl_common.initial_cpb_removal_delay_length_minus1 as u32 + 1, true);
      buffer.bs_skip_bits(xxl_common.initial_cpb_removal_delay_length_minus1 as u32 + 1, true);
    }
  }
}

fn sei_pic_timing(buffer: &mut TSStreamBuffer, seq_parameter_set_id: &mut u32, payload_size: u32, st: &State) {
  if *seq_parameter_set_id == u32::MAX && st.extended.seq_parameter_sets.len() == 1 {
    *seq_parameter_set_id = 0;
  }
  if (*seq_parameter_set_id as usize) >= st.extended.seq_parameter_sets.len()
    || !st.extended.seq_parameter_sets[*seq_parameter_set_id as usize].valid
  {
    buffer.bs_skip_bits(payload_size * 8, true);
    return;
  }
  let sps = &st.extended.seq_parameter_sets[*seq_parameter_set_id as usize];
  let frame_field = sps.vui_parameters.frame_field_info_present_flag
    || (sps.general_progressive_source_flag && sps.general_interlaced_source_flag);
  if frame_field {
    buffer.bs_skip_bits(7, true);
  }
  if sps.cpb_dpb_delays_present_flag() {
    let xxl_common = sps.vui_parameters.xxl_common.as_ref().unwrap();
    let au = xxl_common.au_cpb_removal_delay_length_minus1 as u32;
    let dpb = xxl_common.dpb_output_delay_length_minus1 as u32;
    let sub = xxl_common.sub_pic_hrd_params_present_flag;
    buffer.bs_skip_bits(au + dpb + 2, true);
    if sub {
      let dpb_du = xxl_common.dpb_output_delay_du_length_minus1 as u32;
      buffer.bs_skip_bits(dpb_du + 1, true);
    }
  }
}

fn sei_mastering_display(buffer: &mut TSStreamBuffer, st: &mut State) {
  let mut meta = MasteringMetadata2086::new();
  buffer.bs_reset_bits();
  for i in 0..3 {
    meta.primaries[i * 2] = buffer.read_bits2(16, true);
    meta.primaries[(i * 2) + 1] = buffer.read_bits2(16, true);
  }
  meta.primaries[3 * 2] = buffer.read_bits2(16, true);
  meta.primaries[(3 * 2) + 1] = buffer.read_bits2(16, true);

  meta.luminance[1] = buffer.read_bits4(32, true);
  meta.luminance[0] = buffer.read_bits4(32, true);

  let (mut r, mut g, mut b) = (4i32, 4i32, 4i32);
  for c in 0..3 {
    if meta.primaries[c * 2] < 17500 && meta.primaries[(c * 2) + 1] < 17500 {
      b = c as i32;
    } else if meta.primaries[(c * 2) + 1] as i32 - meta.primaries[c * 2] as i32 >= 0 {
      g = c as i32;
    } else {
      r = c as i32;
    }
  }
  if (r | b | g) >= 4 {
    g = 0;
    b = 1;
    r = 2;
  }

  let mut not_valid = false;
  for c in 0..8 {
    if meta.primaries[c] == u16::MAX {
      not_valid = true;
    }
  }

  let mut primaries_str = String::new();
  let mut human_readable = false;

  if !not_valid {
    for v in MASTERING_DISPLAY_COLOR_VOLUME_VALUES.iter() {
      let mut code = v.code;
      for j in 0..2 {
        let g_lo = v.values[0 * 2 + j] as i32 - 25;
        let g_hi = v.values[0 * 2 + j] as i32 + 25;
        let b_lo = v.values[1 * 2 + j] as i32 - 25;
        let b_hi = v.values[1 * 2 + j] as i32 + 25;
        let r_lo = v.values[2 * 2 + j] as i32 - 25;
        let r_hi = v.values[2 * 2 + j] as i32 + 25;
        let w_lo = v.values[3 * 2 + j] as i32 - 2;
        let w_hi = v.values[3 * 2 + j] as i32 + 3;

        let pg = meta.primaries[(g as usize) * 2 + j] as i32;
        let pb = meta.primaries[(b as usize) * 2 + j] as i32;
        let pr = meta.primaries[(r as usize) * 2 + j] as i32;
        let pw = meta.primaries[3 * 2 + j] as i32;

        if pg < g_lo || pg >= g_hi {
          code = 0;
        }
        if pb < b_lo || pb >= b_hi {
          code = 0;
        }
        if pr < r_lo || pr >= r_hi {
          code = 0;
        }
        if pw < w_lo || pw >= w_hi {
          code = 0;
        }
      }
      if code > 0 {
        primaries_str = colour_primaries(code).to_string();
        human_readable = true;
        break;
      }
    }
    if !human_readable {
      primaries_str = format!(
        "R: x={:.6} y={:.6}, G: x={:.6} y={:.6}, B: x={:.6} y={:.6}, White point: x={:.6} y={:.6}",
        meta.primaries[(r as usize) * 2] as f64 / 50000.0,
        meta.primaries[(r as usize) * 2 + 1] as f64 / 50000.0,
        meta.primaries[(g as usize) * 2] as f64 / 50000.0,
        meta.primaries[(g as usize) * 2 + 1] as f64 / 50000.0,
        meta.primaries[(b as usize) * 2] as f64 / 50000.0,
        meta.primaries[(b as usize) * 2 + 1] as f64 / 50000.0,
        meta.primaries[3 * 2] as f64 / 50000.0,
        meta.primaries[3 * 2 + 1] as f64 / 50000.0,
      );
    }
  }

  st.extended.mastering_display_color_primaries = primaries_str;
  let lum_max = meta.luminance[1] as f64 / 10000.0;
  let lum_max_str = if (lum_max - lum_max.floor()).abs() < f64::EPSILON {
    format!("{:.0}", lum_max)
  } else {
    format!("{:.4}", lum_max)
  };
  st.extended.mastering_display_luminance = format!(
    "min: {:.4} cd/m2, max: {} cd/m2",
    meta.luminance[0] as f64 / 10000.0,
    lum_max_str
  );
}

fn vui_parameters(
  buffer: &mut TSStreamBuffer,
  video_param_set_item: &VideoParamSet,
  out: &mut VUIParameters,
  st: &mut State,
) {
  let mut xxl_common = None;
  let mut nal = None;
  let mut vcl = None;
  let mut video_full_range_flag: u8 = 0;
  let mut colour_primaries: u8 = 2;
  let mut transfer_characteristics: u8 = 2;
  let mut matrix_coefficients: u8 = 2;
  let mut colour_description_present_flag = false;

  let aspect_ratio_info_present_flag = buffer.read_bool(true);
  if aspect_ratio_info_present_flag && buffer.read_bits2(8, true) == 0xFF {
    buffer.read_bits4(16, true); // sar_width
    buffer.read_bits4(16, true); // sar_height
  }
  if buffer.read_bool(true) {
    buffer.bs_skip_bits(1, true);
  }
  let video_signal_type_present_flag = buffer.read_bool(true);
  if video_signal_type_present_flag {
    buffer.read_bits2(3, true); // video_format
    video_full_range_flag = buffer.read_bits2(1, true) as u8;
    colour_description_present_flag = buffer.read_bool(true);
    if colour_description_present_flag {
      colour_primaries = buffer.read_bits2(8, true) as u8;
      transfer_characteristics = buffer.read_bits2(8, true) as u8;
      matrix_coefficients = buffer.read_bits2(8, true) as u8;
    }
  }
  if buffer.read_bool(true) {
    st.chroma_sample_loc_type_top_field = buffer.read_exp(true);
    st.chroma_sample_loc_type_bottom_field = buffer.read_exp(true);
  }
  buffer.bs_skip_bits(2, true);
  let frame_field_info_present_flag = buffer.read_bool(true);
  if buffer.read_bool(true) {
    for _ in 0..4 {
      buffer.skip_exp(true);
    }
  }
  let timing_info_present_flag = buffer.read_bool(true);
  if timing_info_present_flag {
    buffer.read_bits8(32, true); // num_units_in_tick
    buffer.read_bits8(32, true); // time_scale
    if buffer.read_bool(true) {
      buffer.skip_exp(true);
    }
    if buffer.read_bool(true) {
      hrd_parameters(
        buffer,
        true,
        video_param_set_item.vps_max_sub_layers as u32,
        &mut xxl_common,
        &mut nal,
        &mut vcl,
      );
    }
  }
  if buffer.read_bool(true) {
    buffer.bs_skip_bits(3, true);
    for _ in 0..5 {
      buffer.skip_exp(true);
    }
  }

  *out = VUIParameters {
    nal,
    vcl,
    xxl_common,
    video_full_range_flag,
    colour_primaries,
    transfer_characteristics,
    matrix_coefficients,
    video_signal_type_present_flag,
    frame_field_info_present_flag,
    colour_description_present_flag,
  };
}

fn short_term_ref_pic_sets(buffer: &mut TSStreamBuffer, num_short_term_ref_pic_sets: u32) {
  let mut num_pics: u32 = 0;
  for st_rps_idx in 0..num_short_term_ref_pic_sets {
    let mut inter_ref_pic_set_prediction_flag = false;
    if st_rps_idx > 0 {
      inter_ref_pic_set_prediction_flag = buffer.read_bool(true);
    }
    if inter_ref_pic_set_prediction_flag {
      let mut delta_idx_minus1 = 0u32;
      if st_rps_idx == num_short_term_ref_pic_sets {
        delta_idx_minus1 = buffer.read_exp(true);
      }
      if delta_idx_minus1 + 1 > st_rps_idx {
        return;
      }
      buffer.bs_skip_bits(1, true);
      buffer.skip_exp(true);
      let mut num_pics_new: u32 = 0;
      for _ in 0..=num_pics {
        if buffer.read_bool(true) {
          num_pics_new += 1;
        } else if buffer.read_bool(true) {
          num_pics_new += 1;
        }
      }
      num_pics = num_pics_new;
    } else {
      let num_negative_pics = buffer.read_exp(true);
      let num_positive_pics = buffer.read_exp(true);
      num_pics = num_negative_pics + num_positive_pics;
      for _ in 0..num_negative_pics {
        buffer.skip_exp(true);
        buffer.bs_skip_bits(1, true);
      }
      for _ in 0..num_positive_pics {
        buffer.skip_exp(true);
        buffer.bs_skip_bits(1, true);
      }
    }
  }
}

fn scaling_list_data(buffer: &mut TSStreamBuffer) {
  for size_id in 0..4 {
    let outer = if size_id == 3 { 2 } else { 6 };
    for _ in 0..outer {
      if !buffer.read_bool(true) {
        buffer.skip_exp(true);
      } else {
        let coef_num = std::cmp::min(64u32, 1u32 << (4 + (size_id << 1)));
        if size_id > 1 {
          buffer.skip_exp(true);
        }
        for _ in 0..coef_num {
          buffer.skip_exp(true);
        }
      }
    }
  }
}

fn profile_tier_level(buffer: &mut TSStreamBuffer, sub_layer_count: u32, st: &mut State) {
  st.profile_space = buffer.read_bits2(2, true) as u32;
  st.tier_flag = buffer.read_bool(true);
  st.profile_idc = buffer.read_bits2(5, true) as u32;

  buffer.bs_skip_bits(32, true);

  st.general_progressive_source_flag = buffer.read_bool(true);
  st.general_interlaced_source_flag = buffer.read_bool(true);
  buffer.bs_skip_bits(1, true);
  buffer.read_bool(true); // general_frame_only_constraint_flag
  buffer.bs_skip_bits(44, true);
  st.level_idc = buffer.read_bits2(8, true) as u32;

  let mut sub_layer_profile_present_flags: Vec<bool> = Vec::new();
  let mut sub_layer_level_present_flags: Vec<bool> = Vec::new();
  for _ in 0..sub_layer_count {
    sub_layer_profile_present_flags.push(buffer.read_bool(true));
    sub_layer_level_present_flags.push(buffer.read_bool(true));
  }
  if sub_layer_count > 0 {
    let to_skip = ((8u32 - sub_layer_count) * 2) as u32;
    // the C# code skips 2 reserved bits before per-sublayer profile/level data
    buffer.bs_skip_bits(2, true);
    // pad sub-layer parsing; original BDInfo expects 8 sublayers worth in 2-bit units already covered
    let _ = to_skip;
  }
  for sub_layer_pos in 0..sub_layer_count as usize {
    if sub_layer_profile_present_flags[sub_layer_pos] {
      buffer.bs_skip_bits(88, true);
    }
    if sub_layer_level_present_flags[sub_layer_pos] {
      buffer.bs_skip_bits(8, true);
    }
  }
}

fn hrd_parameters(
  buffer: &mut TSStreamBuffer,
  common_inf_present_flag: bool,
  max_num_sub_layers_minus1: u32,
  xxl_common: &mut Option<XXLCommon>,
  nal: &mut Option<XXL>,
  vcl: &mut Option<XXL>,
) {
  let mut dpb_output_delay_du_length_minus1: u8 = 0;
  let mut initial_cpb_removal_delay_length_minus1: u8 = 0;
  let mut au_cpb_removal_delay_length_minus1: u8 = 0;
  let mut dpb_output_delay_length_minus1: u8 = 0;
  let mut nal_hrd_parameters_present_flag = false;
  let mut vcl_hrd_parameters_present_flag = false;
  let mut sub_pic_hrd_params_present_flag = false;

  if common_inf_present_flag {
    nal_hrd_parameters_present_flag = buffer.read_bool(true);
    vcl_hrd_parameters_present_flag = buffer.read_bool(true);
    if nal_hrd_parameters_present_flag || vcl_hrd_parameters_present_flag {
      sub_pic_hrd_params_present_flag = buffer.read_bool(true);
      if sub_pic_hrd_params_present_flag {
        buffer.bs_skip_bits(8, true);
        buffer.read_bits2(5, true); // du_cpb_removal_delay_increment_length_minus1
        buffer.bs_skip_bits(1, true);
        dpb_output_delay_du_length_minus1 = buffer.read_bits2(5, true) as u8;
      }
      buffer.read_bits2(4, true); // bit_rate_scale
      buffer.read_bits2(4, true); // cpb_size_scale
      if sub_pic_hrd_params_present_flag {
        buffer.bs_skip_bits(4, true);
      }
      initial_cpb_removal_delay_length_minus1 = buffer.read_bits2(5, true) as u8;
      au_cpb_removal_delay_length_minus1 = buffer.read_bits2(5, true) as u8;
      dpb_output_delay_length_minus1 = buffer.read_bits2(5, true) as u8;
    }
  }

  for _num_sub_layer in 0..=max_num_sub_layers_minus1 {
    let mut cpb_cnt_minus1: u32 = 0;
    let mut fixed_pic_rate_within_cvs_flag = true;
    let mut low_delay_hrd_flag = false;
    let fixed_pic_rate_general_flag = buffer.read_bool(true);
    if !fixed_pic_rate_general_flag {
      fixed_pic_rate_within_cvs_flag = buffer.read_bool(true);
    }
    if fixed_pic_rate_within_cvs_flag {
      buffer.skip_exp(true);
    } else {
      low_delay_hrd_flag = buffer.read_bool(true);
    }
    if !low_delay_hrd_flag {
      cpb_cnt_minus1 = buffer.read_exp(true);
      if cpb_cnt_minus1 > 31 {
        return;
      }
    }
    if nal_hrd_parameters_present_flag || vcl_hrd_parameters_present_flag {
      *xxl_common = Some(XXLCommon {
        sub_pic_hrd_params_present_flag,
        dpb_output_delay_du_length_minus1: dpb_output_delay_du_length_minus1 as u16,
        initial_cpb_removal_delay_length_minus1: initial_cpb_removal_delay_length_minus1 as u16,
        au_cpb_removal_delay_length_minus1: au_cpb_removal_delay_length_minus1 as u16,
        dpb_output_delay_length_minus1: dpb_output_delay_length_minus1 as u16,
      });
    }
    if nal_hrd_parameters_present_flag {
      *nal = Some(sub_layer_hrd_parameters(
        buffer,
        sub_pic_hrd_params_present_flag,
        cpb_cnt_minus1,
      ));
    }
    if vcl_hrd_parameters_present_flag {
      *vcl = Some(sub_layer_hrd_parameters(
        buffer,
        sub_pic_hrd_params_present_flag,
        cpb_cnt_minus1,
      ));
    }
  }
}

fn sub_layer_hrd_parameters(
  buffer: &mut TSStreamBuffer,
  sub_pic_hrd_params_present_flag: bool,
  cpb_cnt_minus1: u32,
) -> XXL {
  for _ in 0..=cpb_cnt_minus1 {
    buffer.read_exp(true); // bit_rate_value_minus1
    buffer.read_exp(true); // cpb_size_value_minus1
    if sub_pic_hrd_params_present_flag {
      buffer.skip_exp_multi(2, true);
    }
    buffer.read_bool(true); // cbr_flag
  }
  XXL {
    cpb_count: cpb_cnt_minus1 + 1,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::bdrom::types::TSStreamType;

  fn hevc_stream(pid: u16) -> TSStreamInfo {
    TSStreamInfo::new(pid, TSStreamType::HEVCVideo as u8)
  }

  #[test]
  fn colour_primaries_table() {
    assert_eq!(colour_primaries(1), "BT.709");
    assert_eq!(colour_primaries(9), "BT.2020");
    assert_eq!(colour_primaries(11), "DCI P3");
    assert_eq!(colour_primaries(12), "Display P3");
    assert_eq!(colour_primaries(0), "");
  }

  #[test]
  fn transfer_characteristics_table() {
    assert_eq!(transfer_characteristics(1), "BT.709");
    assert_eq!(transfer_characteristics(16), "PQ");
    assert_eq!(transfer_characteristics(18), "HLG");
    assert_eq!(transfer_characteristics(0), "");
  }

  #[test]
  fn matrix_coefficients_table() {
    assert_eq!(matrix_coefficients(0), "Identity");
    assert_eq!(matrix_coefficients(9), "BT.2020 non-constant");
    assert_eq!(matrix_coefficients(14), "ICtCp");
    assert_eq!(matrix_coefficients(3), "");
  }

  #[test]
  fn empty_and_garbage_inputs_do_not_panic() {
    let mut persistent = PersistentHevc::default();
    let mut stream = hevc_stream(0x1011);
    let empty: Vec<u8> = Vec::new();
    let mut b = TSStreamBuffer::new(&empty);
    scan(&mut stream, &mut b, false, &mut persistent);
    assert!(!stream.is_initialized);

    let garbage: Vec<u8> = (0..1024u32).map(|i| (i % 256) as u8).collect();
    let mut b2 = TSStreamBuffer::new(&garbage);
    scan(&mut stream, &mut b2, true, &mut persistent);
  }

  /// Pre-seed the persistent state with an SPS (as if parsed from an earlier
  /// PES payload) and confirm a later `scan` on an SPS-free payload still
  /// applies it — i.e. parameter-set state survives across PES calls.
  #[test]
  fn persistent_sps_from_prior_pes_is_applied() {
    let mut persistent = PersistentHevc::default();
    let mut sps = SeqParameterSet {
      profile_space: 0,
      profile_idc: 1, // Main
      level_idc: 120, // -> "Level 4"
      tier_flag: false,
      chroma_format_idc: 1,
      bit_depth_luma_minus8: 0,
      bit_depth_chroma_minus8: 0,
      valid: true,
      ..Default::default()
    };
    sps.vui_parameters = VUIParameters::default();
    persistent.extended.seq_parameter_sets.push(sps);

    let mut stream = hevc_stream(0x1011);
    let payload: Vec<u8> = vec![0u8; 8]; // no NAL units
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, false, &mut persistent);

    // The carried SPS initializes the stream and produces profile text.
    assert!(stream.is_initialized);
    assert!(stream.encoding_profile.starts_with("Main"));
    // State is retained for subsequent calls.
    assert_eq!(persistent.extended.seq_parameter_sets.len(), 1);
  }

  #[test]
  fn hdr10_label_uses_persistent_metadata() {
    // SPS describing BT.2020 + PQ 10-bit 4:2:0, plus mastering metadata that
    // would have arrived in a separate SEI PES, both held in persistent state.
    let mut persistent = PersistentHevc::default();
    let mut vui = VUIParameters::default();
    vui.video_signal_type_present_flag = true;
    vui.colour_description_present_flag = true;
    vui.colour_primaries = 9; // BT.2020
    vui.transfer_characteristics = 16; // PQ
    vui.matrix_coefficients = 9;
    let sps = SeqParameterSet {
      profile_idc: 2, // Main 10
      level_idc: 120,
      chroma_format_idc: 1,
      bit_depth_luma_minus8: 2, // 10-bit
      bit_depth_chroma_minus8: 2,
      vui_parameters: vui,
      valid: true,
      ..Default::default()
    };
    persistent.extended.seq_parameter_sets.push(sps);
    persistent.extended.mastering_display_color_primaries = "BT.2020".to_string();

    let mut stream = hevc_stream(0x1011); // pid < 4117 -> not Dolby Vision
    let payload: Vec<u8> = vec![0u8; 8];
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, false, &mut persistent);

    assert!(stream.is_initialized);
    assert!(stream.extended_format_info.iter().any(|s| s == "HDR10"));
  }

  // ====================================================================
  // Pre-seeded SPS application-logic coverage (no bitstream needed).
  // ====================================================================

  fn apply_sps(sps: SeqParameterSet, pid: u16, diag: bool) -> TSStreamInfo {
    let mut persistent = PersistentHevc::default();
    persistent.extended.seq_parameter_sets.push(sps);
    let mut stream = hevc_stream(pid);
    let payload: Vec<u8> = vec![0u8; 8];
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, diag, &mut persistent);
    stream
  }

  fn base_sps() -> SeqParameterSet {
    SeqParameterSet {
      profile_idc: 1,
      level_idc: 120,
      chroma_format_idc: 1,
      bit_depth_luma_minus8: 0,
      bit_depth_chroma_minus8: 0,
      valid: true,
      ..Default::default()
    }
  }

  #[test]
  fn profile_and_level_label_variants() {
    // Each profile_idc maps to its label; profile 0 emits no label text.
    for (idc, label) in [(0u32, ""), (1, "Main"), (2, "Main 10"), (3, "Main Still")] {
      let mut sps = base_sps();
      sps.profile_idc = idc;
      let s = apply_sps(sps, 0x1011, false);
      assert!(s.is_initialized);
      if !label.is_empty() {
        assert!(s.encoding_profile.contains(label), "{} / {}", idc, s.encoding_profile);
      }
    }
    // Decimal level (123 -> 4.1) vs integer (120 -> 4); High tier label.
    let mut sps = base_sps();
    sps.level_idc = 123;
    sps.tier_flag = true;
    let s = apply_sps(sps, 0x1011, false);
    assert!(s.encoding_profile.contains("Level 4.1"));
    assert!(s.encoding_profile.contains("High"));

    let mut sps = base_sps();
    sps.level_idc = 120;
    let s = apply_sps(sps, 0x1011, false);
    assert!(s.encoding_profile.contains("Level 4 "));
    assert!(s.encoding_profile.contains("Main"));
  }

  #[test]
  fn bit_depth_label_only_when_luma_equals_chroma() {
    let mut sps = base_sps();
    sps.bit_depth_luma_minus8 = 2;
    sps.bit_depth_chroma_minus8 = 2;
    let s = apply_sps(sps, 0x1011, false);
    assert!(s.extended_format_info.iter().any(|x| x == "10 bits"));

    let mut sps = base_sps();
    sps.bit_depth_luma_minus8 = 2;
    sps.bit_depth_chroma_minus8 = 0; // mismatch -> no bit-depth line
    let s = apply_sps(sps, 0x1011, false);
    assert!(!s.extended_format_info.iter().any(|x| x.ends_with("bits")));
  }

  fn hdr_sps() -> SeqParameterSet {
    let mut vui = VUIParameters::default();
    vui.video_signal_type_present_flag = true;
    vui.colour_description_present_flag = true;
    vui.colour_primaries = 9; // BT.2020
    vui.transfer_characteristics = 16; // PQ
    vui.matrix_coefficients = 9;
    SeqParameterSet {
      profile_idc: 2,
      level_idc: 153,
      chroma_format_idc: 1,
      bit_depth_luma_minus8: 2,
      bit_depth_chroma_minus8: 2,
      vui_parameters: vui,
      valid: true,
      ..Default::default()
    }
  }

  #[test]
  fn hdr10_plus_and_dolby_vision_labels() {
    // HDR10+ when the persistent flag is set (pid < 4117).
    let mut persistent = PersistentHevc::default();
    persistent.extended.seq_parameter_sets.push(hdr_sps());
    persistent.extended.mastering_display_color_primaries = "BT.2020".to_string();
    persistent.is_hdr10_plus = true;
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&[0u8; 8]);
    scan(&mut stream, &mut b, false, &mut persistent);
    assert!(stream.extended_format_info.iter().any(|s| s == "HDR10+"));

    // Dolby Vision when pid >= 4117.
    let mut persistent = PersistentHevc::default();
    persistent.extended.seq_parameter_sets.push(hdr_sps());
    persistent.extended.mastering_display_color_primaries = "BT.2020".to_string();
    let mut stream = hevc_stream(4117);
    let mut b = TSStreamBuffer::new(&[0u8; 8]);
    scan(&mut stream, &mut b, false, &mut persistent);
    assert!(stream.extended_format_info.iter().any(|s| s == "Dolby Vision"));
  }

  #[test]
  fn extended_diagnostics_emits_chroma_range_and_colour_detail() {
    let mut sps = hdr_sps();
    sps.chroma_format_idc = 2; // 4:2:2
    sps.vui_parameters.video_full_range_flag = 1;
    let s = apply_sps(sps, 0x1011, true);
    assert!(s.extended_format_info.iter().any(|x| x == "4:2:2"));
    assert!(s.extended_format_info.iter().any(|x| x == "Full Range"));
    assert!(s.extended_format_info.iter().any(|x| x == "BT.2020"));
    assert!(s.extended_format_info.iter().any(|x| x == "PQ"));
    assert!(s.extended_format_info.iter().any(|x| x == "BT.2020 non-constant"));
  }

  #[test]
  fn extended_diagnostics_emits_mastering_and_light_level() {
    let mut persistent = PersistentHevc::default();
    persistent.extended.seq_parameter_sets.push(base_sps());
    persistent.extended.mastering_display_color_primaries = "BT.2020".to_string();
    persistent.extended.mastering_display_luminance = "min: 0.0050 cd/m2, max: 1000 cd/m2".to_string();
    persistent.extended.light_level_available = true;
    persistent.extended.maximum_content_light_level = 1000;
    persistent.extended.maximum_frame_average_light_level = 400;
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&[0u8; 8]);
    scan(&mut stream, &mut b, true, &mut persistent);
    assert!(
      stream
        .extended_format_info
        .iter()
        .any(|x| x.contains("Mastering display color primaries"))
    );
    assert!(
      stream
        .extended_format_info
        .iter()
        .any(|x| x.contains("Maximum Content Light Level: 1000"))
    );
  }

  // ====================================================================
  // Synthesized NAL bitstreams to drive the actual parser functions.
  // ====================================================================

  struct Bits {
    v: Vec<u8>,
  }
  impl Bits {
    fn new() -> Self {
      Self { v: Vec::new() }
    }
    fn u(&mut self, val: u64, n: u32) {
      for i in (0..n).rev() {
        self.v.push(((val >> i) & 1) as u8);
      }
    }
    fn ue(&mut self, val: u32) {
      let code = val as u64 + 1;
      let m = 63 - code.leading_zeros();
      for _ in 0..m {
        self.v.push(0);
      }
      self.u(code, m + 1);
    }
    fn bytes(&self) -> Vec<u8> {
      let mut out = vec![0u8; (self.v.len() + 7) / 8];
      for (i, b) in self.v.iter().enumerate() {
        if *b == 1 {
          out[i / 8] |= 1 << (7 - (i % 8));
        }
      }
      out
    }
  }

  #[test]
  fn hrd_buffer_count_keeps_buffering_period_aligned() {
    for sub_pic in [false, true] {
      let mut bits = Bits::new();
      bits.u(1, 2); // VCL HRD only
      bits.u(sub_pic as u64, 1);
      if sub_pic {
        bits.u(0, 8 + 5 + 1 + 5);
      }
      bits.u(0, 4 + 4); // bit rate and CPB size scales
      if sub_pic {
        bits.u(0, 4);
      }
      bits.u(3, 5); // four-bit initial delays
      bits.u(0, 5 + 5);
      bits.u(1, 1); // fixed picture rate
      bits.ue(0);
      bits.ue(1); // two coded picture buffers
      for _ in 0..2 {
        bits.ue(10);
        bits.ue(20);
        if sub_pic {
          bits.ue(1);
          bits.ue(2);
        }
        bits.u(1, 1);
      }
      bits.u(0, if sub_pic { 32 } else { 16 }); // initial delay pairs
      bits.u(0xAB, 8);

      let bytes = bits.bytes();
      let mut buffer = TSStreamBuffer::new(&bytes);
      let (mut common, mut nal, mut vcl) = (None, None, None);
      hrd_parameters(&mut buffer, true, 0, &mut common, &mut nal, &mut vcl);
      assert!(nal.is_none());
      assert_eq!(vcl.as_ref().unwrap().cpb_count, 2);
      sei_buffering_period_xxl(&mut buffer, common.as_ref(), false, vcl.as_ref(), 0);
      assert_eq!(buffer.read_bits2(8, true), 0xAB);
    }
  }

  /// Insert H.26x emulation-prevention bytes (00 00 03) so the parser's
  /// EP-removing reader decodes the RBSP back to our intended bits.
  fn ep_encode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut zeros = 0;
    for &b in data {
      if zeros >= 2 && b <= 3 {
        out.push(3);
        zeros = 0;
      }
      out.push(b);
      if b == 0 {
        zeros += 1;
      } else {
        zeros = 0;
      }
    }
    out
  }

  /// Build a NAL: 4-byte start code + 2-byte NAL header + EP-encoded RBSP.
  fn nal(nal_type: u8, rbsp: &[u8]) -> Vec<u8> {
    let header = ((nal_type as u16) << 9) | 1; // forbidden=0, layer=0, tid+1=1
    let mut body = vec![(header >> 8) as u8, (header & 0xFF) as u8];
    body.extend_from_slice(rbsp);
    let mut out = vec![0u8, 0, 0, 1];
    out.extend(ep_encode(&body));
    out
  }

  fn ptl_bits(b: &mut Bits, profile_idc: u64, level_idc: u64) {
    b.u(0, 2); // general_profile_space
    b.u(0, 1); // general_tier_flag (Main)
    b.u(profile_idc, 5); // general_profile_idc
    b.u(0xFFFF_FFFF, 32); // compatibility flags (skipped)
    b.u(1, 1); // progressive_source_flag
    b.u(0, 1); // interlaced_source_flag
    b.u(0, 1); // non_packed_constraint_flag (skipped)
    b.u(1, 1); // frame_only_constraint_flag
    b.u((1u64 << 44) - 1, 44); // reserved (skipped)
    b.u(level_idc, 8); // general_level_idc
  }

  fn vps_rbsp() -> Vec<u8> {
    let mut b = Bits::new();
    b.u(0, 4); // vps_video_parameter_set_id = 0
    b.u(0xFF, 8); // reserved (skipped)
    b.u(0, 3); // vps_max_sub_layers_minus1 = 0
    b.u(0x1FFFF, 17); // reserved (skipped)
    ptl_bits(&mut b, 1, 120);
    b.u(1, 1); // vps_sub_layer_ordering_info_present_flag = 1
    for _ in 0..3 {
      b.ue(0);
    }
    b.u(0, 6); // vps_max_layer_id = 0
    b.ue(0); // vps_num_layer_sets_minus1 = 0
    b.u(0, 1); // vps_timing_info_present_flag = 0
    b.u(0, 1); // vps_extension_flag = 0
    b.bytes()
  }

  fn sps_rbsp(profile_idc: u64, level_idc: u64, chroma: u32, depth_minus8: u32) -> Vec<u8> {
    let mut b = Bits::new();
    b.u(0, 4); // sps_video_parameter_set_id = 0
    b.u(0, 3); // sps_max_sub_layers_minus1 = 0
    b.u(1, 1); // sps_temporal_id_nesting (skipped)
    ptl_bits(&mut b, profile_idc, level_idc);
    b.ue(0); // sps_seq_parameter_set_id = 0
    b.ue(chroma); // chroma_format_idc
    b.ue(1920); // pic_width_in_luma_samples
    b.ue(1080); // pic_height_in_luma_samples
    b.u(0, 1); // conformance_window_flag = 0
    b.ue(depth_minus8); // bit_depth_luma_minus8
    b.ue(depth_minus8); // bit_depth_chroma_minus8
    b.ue(4); // log2_max_pic_order_cnt_lsb_minus4
    b.u(1, 1); // sps_sub_layer_ordering_info_present_flag = 1
    for _ in 0..3 {
      b.ue(0);
    }
    for _ in 0..6 {
      b.ue(0);
    }
    b.u(0, 1); // scaling_list_enabled_flag = 0
    b.u(0, 2); // amp_enabled + sao
    b.u(0, 1); // pcm_enabled_flag = 0
    b.ue(0); // num_short_term_ref_pic_sets = 0
    b.u(0, 1); // long_term_ref_pics_present_flag = 0
    b.u(0, 2); // temporal_mvp + strong_intra_smoothing
    b.u(1, 1); // vui_parameters_present_flag = 1
    // VUI
    b.u(1, 1); // aspect_ratio_info_present_flag = 1
    b.u(1, 8); // aspect_ratio_idc = 1
    b.u(0, 1); // overscan_info_present_flag = 0
    b.u(1, 1); // video_signal_type_present_flag = 1
    b.u(5, 3); // video_format
    b.u(0, 1); // video_full_range_flag
    b.u(1, 1); // colour_description_present_flag = 1
    b.u(9, 8); // colour_primaries = BT.2020
    b.u(16, 8); // transfer_characteristics = PQ
    b.u(9, 8); // matrix_coefficients
    b.u(0, 1); // chroma_loc_info_present_flag = 0
    b.u(0, 2); // skip 2
    b.u(0, 1); // frame_field_info_present_flag = 0
    b.u(0, 1); // default_display_window_flag = 0
    b.u(0, 1); // vui_timing_info_present_flag = 0
    b.u(0, 1); // bitstream_restriction_flag = 0
    b.u(1, 1); // rbsp trailing
    b.bytes()
  }

  #[test]
  fn synthesized_vps_sps_is_parsed() {
    let mut payload = nal(32, &vps_rbsp());
    payload.extend(nal(33, &sps_rbsp(2, 123, 1, 2)));

    let mut persistent = PersistentHevc::default();
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, false, &mut persistent);

    assert!(stream.is_initialized, "SPS should initialize the stream");
    assert!(
      stream.encoding_profile.contains("Main 10"),
      "{}",
      stream.encoding_profile
    );
    assert!(
      stream.encoding_profile.contains("Level 4.1"),
      "{}",
      stream.encoding_profile
    );
    assert!(stream.extended_format_info.iter().any(|x| x == "10 bits"));
    assert!(stream.extended_format_info.iter().any(|x| x == "BT.2020"));
    // The parser captured one VPS and one SPS.
    assert_eq!(persistent.extended.video_param_sets.len(), 1);
    assert!(!persistent.extended.seq_parameter_sets.is_empty());
  }

  #[test]
  fn synthesized_vps_sps_extended_diagnostics() {
    let mut payload = nal(32, &vps_rbsp());
    payload.extend(nal(33, &sps_rbsp(1, 120, 2, 0))); // Main, 4:2:2, 8-bit

    let mut persistent = PersistentHevc::default();
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, true, &mut persistent);

    assert!(stream.is_initialized);
    assert!(stream.encoding_profile.contains("Main"));
    // extended diagnostics surfaces the chroma sub-sampling and colour detail.
    assert!(stream.extended_format_info.iter().any(|x| x == "4:2:2"));
    assert!(stream.extended_format_info.iter().any(|x| x == "BT.2020"));
  }

  #[test]
  fn synthesized_sps_without_vps_is_ignored() {
    // An SPS referencing VPS id 0 with no VPS present must not initialize.
    let payload = nal(33, &sps_rbsp(2, 120, 1, 2));
    let mut persistent = PersistentHevc::default();
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, false, &mut persistent);
    assert!(!stream.is_initialized);
  }

  fn pps_rbsp() -> Vec<u8> {
    let mut b = Bits::new();
    b.ue(0); // pps_pic_parameter_set_id = 0
    b.ue(0); // pps_seq_parameter_set_id = 0
    b.u(0, 1); // dependent_slice_segments_enabled_flag = 0
    b.u(0, 1); // output_flag_present (skip)
    b.u(0, 3); // num_extra_slice_header_bits = 0
    b.u(0, 2); // sign_data_hiding + cabac_init (skip)
    b.ue(0); // num_ref_idx_l0_default_active_minus1
    b.ue(0); // num_ref_idx_l1_default_active_minus1
    b.ue(0); // init_qp_minus26
    b.u(0, 2); // constrained_intra_pred + transform_skip (skip)
    b.u(0, 1); // cu_qp_delta_enabled_flag = 0
    b.ue(0); // pps_cb_qp_offset
    b.ue(0); // pps_cr_qp_offset
    b.u(0, 4); // chroma-qp/weighted/transquant (skip)
    b.u(0, 1); // tiles_enabled_flag = 0
    b.u(0, 1); // entropy_coding_sync_enabled (skip)
    b.u(0, 1); // loop_filter_across_slices (skip)
    b.u(0, 1); // deblocking_filter_control_present_flag = 0
    b.u(0, 1); // pps_scaling_list_data_present_flag = 0
    b.u(0, 1); // lists_modification_present (skip)
    b.ue(0); // log2_parallel_merge_level_minus2
    b.u(0, 1); // slice_segment_header_extension (skip)
    b.u(0, 1); // pps_extension_present_flag = 0
    b.u(1, 1); // rbsp trailing
    b.bytes()
  }

  fn slice_rbsp() -> Vec<u8> {
    let mut b = Bits::new();
    b.u(1, 1); // first_slice_segment_in_pic_flag = 1
    b.ue(0); // slice_pic_parameter_set_id = 0
    b.ue(2); // slice_type = 2 (I) -> frame_type_read
    b.u(1, 1); // trailing
    b.bytes()
  }

  #[test]
  fn synthesized_pps_slice_and_aud_are_parsed() {
    // VPS + SPS + PPS + AUD + slice in one PES exercises pic_parameter_set,
    // access_unit_delimiter and slice_segment_layer.
    let mut payload = nal(32, &vps_rbsp());
    payload.extend(nal(33, &sps_rbsp(1, 120, 1, 0)));
    payload.extend(nal(34, &pps_rbsp()));
    payload.extend(nal(35, &[0x50, 0x00, 0x00])); // AUD
    payload.extend(nal(1, &slice_rbsp())); // TRAIL_R slice

    let mut persistent = PersistentHevc::default();
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, false, &mut persistent);

    assert!(stream.is_initialized);
    assert!(!persistent.extended.pic_parameter_sets.is_empty(), "PPS parsed");
  }

  #[test]
  fn synthesized_sei_mastering_and_light_level_drive_hdr10() {
    // VPS + SPS (BT.2020/PQ 10-bit) + an SEI carrying mastering-display
    // (137) and content-light-level (144) payloads. All payload bytes are
    // non-zero so no emulation-prevention/start-code aliasing occurs.
    let mut sei = Vec::new();
    sei.push(0x89); // payload_type = 137 (mastering display)
    sei.push(24); // payload_size
    for v in [8500u16, 39850, 6550, 2300, 35400, 14600, 15635, 16450] {
      sei.extend_from_slice(&v.to_be_bytes());
    }
    sei.extend_from_slice(&0x0098_9680u32.to_be_bytes()); // max luminance
    sei.extend_from_slice(&0x0001_0032u32.to_be_bytes()); // min luminance
    sei.push(0x90); // payload_type = 144 (content light level)
    sei.push(4); // payload_size
    sei.extend_from_slice(&1000u16.to_be_bytes()); // MaxCLL
    sei.extend_from_slice(&400u16.to_be_bytes()); // MaxFALL
    sei.push(0x80); // rbsp trailing (absorbed by the element-size - 1)

    let mut payload = nal(32, &vps_rbsp());
    payload.extend(nal(33, &sps_rbsp(2, 120, 1, 2))); // Main 10, BT.2020/PQ
    payload.extend(nal(39, &sei)); // SEI prefix

    let mut persistent = PersistentHevc::default();
    let mut stream = hevc_stream(0x1011);
    let mut b = TSStreamBuffer::new(&payload);
    scan(&mut stream, &mut b, true, &mut persistent);

    assert!(stream.is_initialized);
    assert!(
      !persistent.extended.mastering_display_color_primaries.is_empty(),
      "mastering display parsed"
    );
    assert_eq!(persistent.extended.maximum_content_light_level, 1000);
    assert_eq!(persistent.extended.maximum_frame_average_light_level, 400);
    assert!(stream.extended_format_info.iter().any(|s| s == "HDR10"));
  }
}
