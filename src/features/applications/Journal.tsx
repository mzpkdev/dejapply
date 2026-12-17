import { useQuery } from "@tanstack/react-query";
import { useState, useEffect } from "react";

import { commands, keys } from "../../lib/commands.ts";
import { formatDate, today } from "../../lib/format.ts";
import { Icon, cn } from "../../ui-toolkit/index.ts";
import { activity, searchLimit } from "./activity.ts";
import { Horizon } from "./Horizon.tsx";

const dayName = new Intl.DateTimeFormat(undefined, { weekday: "short", timeZone: "UTC" });

export function Journal() {
  const profile = useQuery({ queryKey: keys.profile, queryFn: commands.getProfile });
  const firstName = profile.data?.basics.name.trim().split(/\s+/)[0];
  const query = { limit: searchLimit };
  const all = useQuery({
    queryKey: keys.search(query),
    queryFn: () => commands.searchApplications(query),
  });
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    // Refresh the greeting and calendar even if the desktop stays open overnight.
    const refresh = () => setNow(new Date());
    const timer = window.setInterval(refresh, 60000);
    window.addEventListener("focus", refresh);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", refresh);
    };
  }, []);
  const hour = now.getHours();
  const greeting = hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";
  const currentDay = today();
  const { days, sent, counts } = activity(all.data ?? [], currentDay);
  const offers = counts.get("offer");
  const interviews = counts.get("interviewing");
  const milestone = offers
    ? `${offers} ${offers === 1 ? "offer" : "offers"} on the table. Congratulations!`
    : interviews
      ? `You're interviewing for ${interviews} ${interviews === 1 ? "role" : "roles"}. Good luck!`
      : null;
  return (
    <section
      aria-label="Job search activity"
      className="relative isolate overflow-hidden rounded-2xl bg-skyline"
    >
      <Horizon />
      <div className="relative flex min-h-44 w-[52%] flex-col justify-center gap-2 px-6 py-5 lg:min-h-52 lg:px-9 [@media(max-height:600px)]:min-h-0 [@media(max-height:600px)]:py-3">
        <div className="text-[11px] font-bold tracking-[.15em] text-zinc-600 uppercase">
          {now.toLocaleDateString(undefined, { weekday: "long", month: "long", day: "numeric" })}
        </div>
        <h1 className="truncate font-serif text-[clamp(1.5rem,3vw,2.4rem)] font-semibold tracking-tight">
          {greeting}
          {firstName && `, ${firstName}`}.
        </h1>
        {all.data && (
          <div className="text-[13px] text-zinc-800 lg:text-sm">
            {milestone ??
              (sent
                ? `You sent ${sent} ${sent === 1 ? "application" : "applications"} in the last 7 days.`
                : all.data.length
                  ? "A quiet week. Take your next step at your own pace."
                  : "This is where you’ll see your week take shape.")}
            <ol
              aria-label={`${sent} applications in the last 7 days`}
              className="mt-3 flex gap-2 lg:gap-3 [@media(max-height:600px)]:hidden"
            >
              {days.map(({ date, count }) => {
                const label = `${formatDate(date)} · ${count} sent`;
                return (
                  <li
                    key={date}
                    title={label}
                    aria-label={label}
                    className="flex flex-col items-center gap-1 text-[11px]"
                  >
                    <span
                      className={cn(
                        "flex size-6 items-center justify-center rounded-full border border-current/20 font-semibold",
                        count > 0 ? "border-transparent bg-action text-white" : "bg-paper/35",
                        date === currentDay && "outline-1 outline-offset-2 outline-accent",
                      )}
                    >
                      {count === 1 ? <Icon name="check" /> : count || "·"}
                    </span>
                    {dayName.format(new Date(date))}
                  </li>
                );
              })}
            </ol>
            {all.data.length === searchLimit && (
              <p className="mt-1 text-xs">Based on the latest {searchLimit} applications</p>
            )}
          </div>
        )}
      </div>
    </section>
  );
}
