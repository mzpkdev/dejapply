import { Link, Outlet, createRootRoute, useLocation } from "@tanstack/react-router";

import appIcon from "../../src-tauri/app-icon.svg";
import { QuickFind } from "../features/applications/index.ts";
import { useToday } from "../lib/useToday.ts";
import { buttonClass, Icon, ToastHost } from "../ui-toolkit/index.ts";

export const Route = createRootRoute({ component: Root });

function CurrentDate() {
  const day = useToday();
  return (
    <time dateTime={day} className="text-sm text-zinc-500 max-[780px]:hidden">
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
            className="flex items-center gap-2.5 font-serif text-[19px] font-semibold tracking-[-0.035em] whitespace-nowrap"
          >
            <img src={appIcon} alt="" width="44" height="44" className="-mx-1.5" />
            Déjà Apply
          </Link>
          <nav aria-label="Main" className="flex h-full gap-5 lg:gap-[30px]">
            <Link
              to="/"
              activeOptions={{ exact: true, includeSearch: false }}
              aria-current={path.startsWith("/applications/") ? "page" : undefined}
              className="nav-link"
            >
              Applications
            </Link>
            <Link to="/positions" className="nav-link">
              Positions
            </Link>
            <Link to="/resumes" className="nav-link">
              CVs
            </Link>
          </nav>
          <div className="ml-auto flex shrink-0 items-center gap-5">
            <CurrentDate />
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
      {path !== "/" && <QuickFind />}
      <Outlet />
      <ToastHost />
    </>
  );
}
