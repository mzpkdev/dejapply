import { useEffect, useState } from "react";

import { today } from "./format.ts";

/** Keep local calendar dates current across midnight and desktop sleep. */
export function useToday() {
  const [now, setNow] = useState(today);
  useEffect(() => {
    const refresh = () => setNow(today());
    const timer = window.setInterval(refresh, 60000);
    window.addEventListener("focus", refresh);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", refresh);
    };
  }, []);
  return now;
}
