import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { RenjuBoard, type RenjuBoardProps } from "./index";
export type BoardImageFormat = "png" | "svg";
export interface BoardImageOptions {
  format?: BoardImageFormat;
  pixels?: number;
}
export interface BoardImage {
  blob: Blob;
  format: BoardImageFormat;
  width: number;
  height: number;
  revision: string;
}
/** Same renderer as the interactive board. No DOM screenshot or independent rules. */
export function renderBoardSvg(props: RenjuBoardProps, pixels = 1024): string {
  if (!Number.isInteger(pixels) || pixels < 128 || pixels > 4096)
    throw new Error("Image size must be 128..4096");
  const text = renderToStaticMarkup(
    createElement(RenjuBoard, {
      ...props,
      interaction: "readonly",
      size: pixels,
    }),
  );
  // Keep local SVG marker references; prohibit external resources in portable images.
  if (
    [...text.matchAll(/<[^>]+>/g)].some(
      ([tag]) =>
        /\s(?:href|src|xlink:href)\s*=/i.test(tag) ||
        /url\s*\(\s*(?!#)/i.test(tag),
    )
  )
    throw new Error("External resources are not allowed in board images");
  return text.replace(
    /^<svg/,
    `<svg xmlns="http://www.w3.org/2000/svg" width="${pixels}" height="${pixels}"`,
  );
}
export async function createBoardImage(
  props: RenjuBoardProps,
  options: BoardImageOptions = {},
): Promise<BoardImage> {
  const pixels = options.pixels ?? 1024,
    format = options.format ?? "png";
  if (format !== "png" && format !== "svg")
    throw new Error("Unsupported image format");
  const svg = new Blob([renderBoardSvg(props, pixels)], {
    type: "image/svg+xml;charset=utf-8",
  });
  if (format === "svg")
    return {
      blob: svg,
      format,
      width: pixels,
      height: pixels,
      revision: props.snapshot.revision,
    };
  const url = URL.createObjectURL(svg);
  try {
    const image = new Image();
    image.src = url;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = pixels;
    canvas.height = pixels;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.drawImage(image, 0, 0, pixels, pixels);
    const blob = await new Promise<Blob>((resolve, reject) =>
      canvas.toBlob(
        (b) => (b ? resolve(b) : reject(new Error("PNG encoding failed"))),
        "image/png",
      ),
    );
    return {
      blob,
      format,
      width: pixels,
      height: pixels,
      revision: props.snapshot.revision,
    };
  } finally {
    URL.revokeObjectURL(url);
  }
}
export interface ImageOutput {
  save(
    image: BoardImage,
    filename?: string,
  ): Promise<"saved" | "downloadStarted" | "cancelled">;
  copy(image: Promise<BoardImage>): Promise<void>;
}
export function browserImageOutput(): ImageOutput {
  return {
    async save(image, filename = `renju-board.${image.format}`) {
      if (
        !filename.endsWith(`.${image.format}`) ||
        /[\\/\x00-\x1f]/.test(filename)
      )
        throw new Error("Invalid image filename");
      const url = URL.createObjectURL(image.blob),
        a = document.createElement("a");
      a.href = url;
      a.download = filename;
      a.click();
      // A download request is not confirmation that the user saved the file.
      setTimeout(() => URL.revokeObjectURL(url), 30_000);
      return "downloadStarted";
    },
    async copy(image) {
      void image.catch(() => {});
      if (
        !globalThis.isSecureContext ||
        !navigator.clipboard?.write ||
        typeof ClipboardItem === "undefined"
      )
        throw new Error(
          "Image clipboard unavailable; use a secure context and an explicit copy action",
        );
      const png = image.then((value) => {
        if (value.format !== "png")
          throw new Error("Clipboard requires PNG image data");
        return value.blob;
      });
      // Start write in the click handler, before awaiting PNG encoding (user activation).
      await navigator.clipboard.write([
        new ClipboardItem({ "image/png": png }),
      ]);
    },
  };
}
export function tauriImageOutput(
  invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T>,
): ImageOutput {
  return {
    async save(image, filename = `renju-board.${image.format}`) {
      return invoke<"saved" | "cancelled">("renju_save_board_image", {
        bytes: Array.from(new Uint8Array(await image.blob.arrayBuffer())),
        format: image.format,
        filename,
      });
    },
    async copy(image) {
      const value = await image;
      if (value.format !== "png")
        throw new Error("Clipboard requires PNG image data");
      await invoke<void>("renju_copy_board_image", {
        bytes: Array.from(new Uint8Array(await value.blob.arrayBuffer())),
      });
    },
  };
}
