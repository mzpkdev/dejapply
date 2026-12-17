import { useEffect, useRef, useState } from "react";

/** A4 width at 96 dpi; documents lay out a 210mm sheet. */
const SHEET_WIDTH = 794;

/**
 * Shows an HTML document as a sheet of paper, scaled down to fit its column.
 * The document is sandboxed without scripts, so it can be measured to size the frame.
 */
export function ScaledFrame({
  html,
  title,
  sheetWidth = SHEET_WIDTH,
}: {
  html: string;
  title: string;
  sheetWidth?: number;
}) {
  const box = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const [width, setWidth] = useState(sheetWidth);
  const [height, setHeight] = useState(1123);

  useEffect(() => {
    const el = box.current;
    if (!el) return undefined;
    const observer = new ResizeObserver(() => setWidth(el.clientWidth));
    observer.observe(el);
    setWidth(el.clientWidth);
    return () => observer.disconnect();
  }, []);

  const scale = Math.min(1, width / sheetWidth);

  function measure() {
    const doc = frame.current?.contentDocument;
    if (doc) setHeight(Math.max(doc.documentElement.scrollHeight, doc.body.scrollHeight));
  }

  return (
    <div
      ref={box}
      className="overflow-hidden rounded-md border border-zinc-200 bg-zinc-100 [color-scheme:light]"
    >
      <div
        className="mx-auto bg-white"
        style={{ width: sheetWidth * scale, height: height * scale }}
      >
        <iframe
          ref={frame}
          title={title}
          sandbox="allow-same-origin"
          srcDoc={html}
          onLoad={measure}
          scrolling="no"
          style={{
            width: sheetWidth,
            height,
            transform: `scale(${scale})`,
            transformOrigin: "top left",
            border: 0,
            display: "block",
          }}
        />
      </div>
    </div>
  );
}
