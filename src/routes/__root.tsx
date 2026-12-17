import { Link, Outlet, createRootRoute, useLocation } from "@tanstack/react-router";

import { QuickFind } from "../features/applications/index.ts";
import { useToday } from "../lib/useToday.ts";
import { buttonClass, Icon, ToastHost } from "../ui-toolkit/index.ts";

export const Route = createRootRoute({ component: Root });

function CurrentDate() {
  const day = useToday();
  return (
    <time dateTime={day} className="hidden text-sm text-zinc-500 min-[826px]:block">
      {new Date(day).toLocaleDateString("en-GB", {
        timeZone: "UTC",
        weekday: "long",
        day: "numeric",
        month: "long",
      })}
    </time>
  );
}

function Root() {
  const path = useLocation({ select: (location) => location.pathname });
  return (
    <>
      <header className="sticky top-0 z-10 bg-paper">
        <div className="page-width flex h-(--header-height) items-center gap-[clamp(2rem,6vw,5.625rem)] border-b border-zinc-200">
          <Link
            to="/"
            className="flex items-center gap-2.5 font-serif text-[19px] font-semibold tracking-[-0.035em]"
          >
            <svg viewBox="0 0 40 30" width="32" fill="none" strokeWidth="1.8" aria-hidden="true">
              <path d="M8 18a12 12 0 0 1 24 0" className="fill-sage/15 stroke-sage" />
              <path d="M2 18h36M7 23h26M15 28h10" className="stroke-accent" />
            </svg>
            hopesndreams
          </Link>
          <nav aria-label="Main" className="flex h-full gap-5 lg:gap-[30px]">
            <Link
              to="/"
              activeOptions={{ exact: true, includeSearch: false }}
              aria-current={path.startsWith("/applications/") ? "page" : undefined}
              className="tab-link"
            >
              Applications
            </Link>
            <Link to="/resumes" className="tab-link">
              CVs
            </Link>
          </nav>
          <div className="ml-auto flex shrink-0 items-center gap-5">
            {path === "/" ? <CurrentDate /> : <QuickFind />}
            <Link
              to="/profile"
              aria-label="Profile settings"
              title="Profile settings"
              className={buttonClass(
                "ghost",
                "md",
                "grid size-9 place-items-center p-0 hover:bg-zinc-100 aria-[current=page]:bg-zinc-100 aria-[current=page]:text-accent",
              )}
            >
              <Icon name="person" className="size-[19px]" />
            </Link>
          </div>
        </div>
      </header>
      <Outlet />
      <ToastHost />
    </>
  );
}
