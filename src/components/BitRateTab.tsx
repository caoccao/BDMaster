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

import { useCallback, useMemo, useRef } from "react";
import ReactECharts from "echarts-for-react";
import type { EChartsOption } from "echarts";
import {
  Box,
  Card,
  CardContent,
  CardHeader,
  Chip,
  Stack,
  Typography,
  useTheme,
} from "@mui/material";
import { useTranslation } from "react-i18next";
import { useAppStore } from "../lib/store";
import { formatBitRate, formatLengthSeconds } from "../lib/format";
import { openSaveChartDialog } from "../lib/dialog";
import { writeBinaryFile } from "../lib/service";
import * as Protocol from "../lib/protocol";
import type { ChartSample } from "../lib/protocol";

type ChartPoint = [number, number];

interface TooltipParam {
  marker?: unknown;
  seriesName?: string;
  value?: unknown;
}

export default function BitRateTab({ playlistName }: { playlistName: string | null }) {
  const { t } = useTranslation();
  const disc = useAppStore((s) => s.disc);

  const playlist = useMemo(() => {
    if (!disc || !playlistName) {
      return null;
    }
    return disc.playlists.find((p) => p.name === playlistName) ?? null;
  }, [disc, playlistName]);

  if (!playlistName) {
    return (
      <Box sx={{ p: 2 }}>
        <Typography variant="body2" color="text.secondary">
          {t("disc.noPlaylistSelected")}
        </Typography>
      </Box>
    );
  }

  return (
    <Box sx={{ p: 1, display: "flex", flexDirection: "column", height: "100%" }}>
      <Card
        variant="outlined"
        sx={{ flex: 1, minHeight: 0, display: "flex", flexDirection: "column" }}
      >
        <CardHeader
          title={`${t("disc.playlist")}: ${playlistName}`}
          subheader={t("disc.viewChart")}
          titleTypographyProps={{ variant: "subtitle1" }}
          subheaderTypographyProps={{ variant: "caption" }}
          sx={{ py: 1, pb: 0.5 }}
        />
        <CardContent sx={{ flex: 1, minHeight: 0, overflow: "hidden", pt: 0, "&:last-child": { pb: 1 } }}>
          {playlist ? (
            <BitRateChart playlistName={playlistName} data={playlist.bitrateSamples ?? []} />
          ) : (
            <Typography variant="body2" color="text.secondary">
              {t("disc.noPlaylistSelected")}
            </Typography>
          )}
        </CardContent>
      </Card>
    </Box>
  );
}

function BitRateChart({ playlistName, data }: { playlistName: string; data: ChartSample[] }) {
  const { t } = useTranslation();
  const theme = useTheme();
  const chartRef = useRef<ReactECharts | null>(null);
  const bitRateFormat = useAppStore((s) => s.config?.formatting.bitRate);
  const setNotification = useAppStore((s) => s.setDialogNotification);

  const sortedData = useMemo(
    () =>
      data
        .filter((d) => Number.isFinite(d.time) && Number.isFinite(d.bitRate) && d.bitRate > 0)
        .slice()
        .sort((a, b) => a.time - b.time),
    [data]
  );

  const seriesData = useMemo(
    () => ({
      one: rollingAverageSeries(sortedData, 1),
      five: rollingAverageSeries(sortedData, 5),
      ten: rollingAverageSeries(sortedData, 10),
    }),
    [sortedData]
  );

  const stats = useMemo(() => {
    const peak = Math.max(...sortedData.map((d) => d.bitRate), 0);
    const average =
      sortedData.length > 0
        ? sortedData.reduce((sum, d) => sum + d.bitRate, 0) / sortedData.length
        : 0;
    const duration = Math.max(...sortedData.map((d) => d.time), 0);
    return { peak, average, duration };
  }, [sortedData]);

  const handleSaveChart = useCallback(async () => {
    const chart = chartRef.current?.getEchartsInstance();
    if (!chart) {
      return;
    }
    try {
      const filePath = await openSaveChartDialog(`${stripExtension(playlistName)}-bitrate.png`);
      if (!filePath) {
        return;
      }

      const dataUrl = chart.getDataURL({
        type: "png",
        pixelRatio: 2,
        backgroundColor: theme.palette.background.paper,
        excludeComponents: ["toolbox"],
      });
      await writeBinaryFile(filePath as string, dataUrlToBytes(dataUrl));
      setNotification({
        title: t("disc.savedTo", { path: filePath }),
        type: Protocol.DialogNotificationType.Info,
      });
    } catch (error) {
      setNotification({
        title: `${error}`,
        type: Protocol.DialogNotificationType.Error,
      });
    }
  }, [playlistName, setNotification, t, theme.palette.background.paper]);

  const option = useMemo<EChartsOption>(() => {
    const textColor = theme.palette.text.primary;
    const mutedColor = theme.palette.text.secondary;
    const gridColor = theme.palette.divider;
    const axisFormatter = (value: number) => formatLengthSeconds(value * 60);
    const bitrateFormatter = (value: number) => formatBitRate(value, bitRateFormat) || "0 bps";
    // Window labels double as ECharts series names and legend keys, so compute
    // them once and reuse to keep the (translated) strings in sync.
    const oneSecLabel = t("disc.window1Sec");
    const fiveSecLabel = t("disc.window5Sec");
    const tenSecLabel = t("disc.window10Sec");

    return {
      backgroundColor: "transparent",
      color: [
        theme.palette.primary.main,
        theme.palette.success.main,
        theme.palette.warning.main,
      ],
      animation: false,
      grid: {
        top: 36,
        right: 24,
        bottom: 74,
        left: 64,
        containLabel: true,
      },
      legend: {
        top: 0,
        textStyle: { color: textColor },
        selected: {
          [oneSecLabel]: true,
          [fiveSecLabel]: false,
          [tenSecLabel]: false,
        },
      },
      toolbox: {
        right: 6,
        top: 0,
        feature: {
          restore: {},
          mySavePng: {
            show: true,
            title: t("disc.save"),
            icon: "path://M5 3h12l4 4v14H3V3h2zm0 2v14h14V8h-5V5H5zm3 0v6h7V5H8zm0 10h8v2H8v-2z",
            onclick: handleSaveChart,
          },
        },
        iconStyle: { borderColor: mutedColor },
      },
      tooltip: {
        trigger: "axis",
        axisPointer: { type: "cross" },
        backgroundColor: theme.palette.background.paper,
        borderColor: gridColor,
        textStyle: { color: textColor },
        formatter: (params: unknown) => {
          const items = normalizeTooltipParams(params);
          const firstValue = pointValue(items[0]?.value);
          const time = firstValue ? formatLengthSeconds(firstValue[0] * 60) : "";
          const rows = items
            .map((item) => {
              const value = pointValue(item.value);
              if (!value) {
                return "";
              }
              const marker = typeof item.marker === "string" ? item.marker : "";
              return `${marker}${item.seriesName ?? ""}: ${bitrateFormatter(value[1])}`;
            })
            .filter(Boolean)
            .join("<br/>");
          return `<strong>${time}</strong><br/>${rows}`;
        },
      },
      xAxis: {
        type: "value",
        name: t("disc.time"),
        nameLocation: "middle",
        nameGap: 34,
        min: 0,
        max: Math.max(stats.duration / 60, 1),
        axisLabel: {
          color: mutedColor,
          formatter: axisFormatter,
        },
        axisLine: { lineStyle: { color: gridColor } },
        splitLine: { lineStyle: { color: gridColor } },
      },
      yAxis: {
        type: "value",
        min: 0,
        axisLabel: {
          color: mutedColor,
          formatter: bitrateFormatter,
        },
        axisLine: { lineStyle: { color: gridColor } },
        splitLine: { lineStyle: { color: gridColor } },
      },
      dataZoom: [
        {
          type: "inside",
          filterMode: "none",
          minSpan: 1,
        },
        {
          type: "slider",
          filterMode: "none",
          height: 22,
          bottom: 24,
          textStyle: { color: mutedColor },
          borderColor: gridColor,
        },
      ],
      series: [
        chartSeries(oneSecLabel, seriesData.one),
        chartSeries(fiveSecLabel, seriesData.five),
        chartSeries(tenSecLabel, seriesData.ten),
      ],
    };
  }, [bitRateFormat, handleSaveChart, seriesData, stats.duration, t, theme]);

  if (data.length === 0) {
    return <Typography variant="body2">{t("disc.noBitRateData")}</Typography>;
  }

  if (sortedData.length === 0) {
    return <Typography variant="body2">{t("disc.noBitRateData")}</Typography>;
  }

  return (
    <Box sx={{ display: "flex", flexDirection: "column", gap: 1, height: "100%", minHeight: 360 }}>
      <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap" }}>
        <Chip size="small" label={`${t("disc.peak")} ${formatBitRate(stats.peak, bitRateFormat)}`} />
        <Chip size="small" label={`${t("disc.average")} ${formatBitRate(stats.average, bitRateFormat)}`} />
        <Chip size="small" label={`${t("disc.length")} ${formatLengthSeconds(stats.duration)}`} />
        <Chip size="small" label={`${sortedData.length.toLocaleString()} ${t("disc.samples")}`} />
      </Stack>
      <Box sx={{ flex: 1, minHeight: 0 }}>
        <ReactECharts
          ref={chartRef}
          option={option}
          notMerge
          lazyUpdate
          style={{ width: "100%", height: "100%", minHeight: 320 }}
        />
      </Box>
    </Box>
  );
}

function rollingAverageSeries(samples: ChartSample[], windowSeconds: number): ChartPoint[] {
  const points: ChartPoint[] = [];
  let start = 0;
  let sum = 0;
  for (let end = 0; end < samples.length; end++) {
    const sample = samples[end];
    sum += sample.bitRate;
    while (start < end && sample.time - samples[start].time >= windowSeconds) {
      sum -= samples[start].bitRate;
      start++;
    }
    const count = end - start + 1;
    points.push([sample.time / 60, sum / count]);
  }
  return points;
}

function chartSeries(name: string, data: ChartPoint[]) {
  return {
    name,
    type: "line" as const,
    data,
    showSymbol: false,
    smooth: true,
    sampling: "lttb" as const,
    lineStyle: { width: name === "1 sec" ? 1.5 : 2 },
    emphasis: { focus: "series" as const },
  };
}

function pointValue(value: unknown): ChartPoint | null {
  if (
    Array.isArray(value) &&
    value.length >= 2 &&
    typeof value[0] === "number" &&
    typeof value[1] === "number"
  ) {
    return [value[0], value[1]];
  }
  return null;
}

function normalizeTooltipParams(params: unknown): TooltipParam[] {
  const items = Array.isArray(params) ? params : [params];
  return items.filter((item): item is TooltipParam => {
    return typeof item === "object" && item !== null && "value" in item;
  });
}

function dataUrlToBytes(dataUrl: string): number[] {
  const comma = dataUrl.indexOf(",");
  const base64 = comma >= 0 ? dataUrl.slice(comma + 1) : dataUrl;
  const binary = window.atob(base64);
  const bytes = new Array<number>(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

function stripExtension(fileName: string): string {
  const trimmed = fileName.trim() || "bitrate";
  return trimmed.replace(/\.[^.\\/]+$/, "").replace(/[<>:"/\\|?*]+/g, "_");
}
