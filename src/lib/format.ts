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

import * as Protocol from "./protocol";

export function shrinkFileName(fileName: string, maxLength: number): string {
  if (fileName.length > maxLength) {
    return "..." + fileName.substring(fileName.length - maxLength + 3);
  }
  return fileName;
}

function precisionToDecimalPlaces(p: Protocol.FormatPrecision): number {
  switch (p) {
    case Protocol.FormatPrecision.Zero: return 0;
    case Protocol.FormatPrecision.One: return 1;
    case Protocol.FormatPrecision.Two: return 2;
    case Protocol.FormatPrecision.Three: return 3;
  }
}

function trimFractionZeros(value: string): string {
  const dot = value.lastIndexOf(".");
  if (dot < 0) {
    return value;
  }
  let v = value;
  while (v.endsWith("0")) v = v.substring(0, v.length - 1);
  if (v.endsWith(".")) {
    v = v.substring(0, v.length - 1);
  }
  return v;
}

function formatScaledValue(value: number, suffix: string, format?: Protocol.ConfigNumberFormat): string {
  const precision = format?.precision ?? Protocol.FormatPrecision.Two;
  const unit = format?.unit ?? Protocol.FormatUnit.KMGT;
  const base = (format?.sizeUnits ?? Protocol.defaultSizeUnits) === Protocol.SizeUnits.Binary ? 1024 : 1000;
  // Each character of the unit (K, KM, KMG, KMGT) represents one power of the base.
  for (let i = unit.length - 1; i >= 0; i--) {
    const divisor = base ** (i + 1);
    if (value >= divisor) {
      const scaled = (value / divisor).toFixed(precisionToDecimalPlaces(precision));
      return `${trimFractionZeros(scaled)} ${unit[i]}${suffix}`;
    }
  }
  return `${value} ${suffix}`;
}

export function formatSize(bytes: number, format?: Protocol.ConfigNumberFormat): string {
  return Number.isFinite(bytes) && bytes > 0 ? formatScaledValue(bytes, "B", format) : "0";
}

export function formatBitRate(bps: number, format?: Protocol.ConfigNumberFormat): string {
  return Number.isFinite(bps) && bps > 0 ? formatScaledValue(bps, "bps", format) : "";
}

export function formatPid(pid: number): string {
  if (!Number.isFinite(pid)) {
    return "";
  }
  return Math.trunc(pid).toString(10);
}

// Length is in 45 kHz units (BD time base) per BDInfo convention.
export function formatLength45k(length45k: number): string {
  return formatLengthSeconds(length45k / 45000.0);
}

export function formatLengthSeconds(totalSeconds: number): string {
  if (!Number.isFinite(totalSeconds) || totalSeconds <= 0) {
    return "00:00:00";
  }
  const total = Math.floor(totalSeconds);
  const ms = Math.floor((totalSeconds - total) * 1000);
  const s = total % 60;
  const m = Math.floor(total / 60) % 60;
  const h = Math.floor(total / 3600);
  const pad = (n: number, w = 2) => n.toString().padStart(w, "0");
  if (ms > 0) {
    return `${pad(h)}:${pad(m)}:${pad(s)}.${pad(ms, 3)}`;
  }
  return `${pad(h)}:${pad(m)}:${pad(s)}`;
}
