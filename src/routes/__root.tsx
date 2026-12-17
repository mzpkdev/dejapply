import { Link, Outlet, createRootRoute, useLocation } from "@tanstack/react-router";

import { QuickFind } from "../features/applications/index.ts";
import { Icon, ToastHost, cn } from "../ui-toolkit/index.ts";

export const Route = createRootRoute({ component: Root });

const navLink =
  "flex items-center gap-2 rounded-lg px-2.5 py-2 text-sm text-zinc-500 data-[status=active]:text-accent hover:bg-zinc-50 hover:text-zinc-900";
const activeNavLink = { className: "bg-zinc-100 font-semibold text-accent" };

function Root() {
  const applications = useLocation({
    select: (location) => location.pathname.startsWith("/applications/"),
  });
  return (
    <>
      <header className="sticky top-0 z-10 border-b border-zinc-200 bg-paper/95 backdrop-blur">
        <div className="mx-auto flex h-16 max-w-6xl items-center gap-4 px-6 lg:gap-10">
          <Link
            to="/"
            className="flex items-center gap-2 font-serif text-lg font-bold tracking-tight"
          >
            <svg
              viewBox="0 0 36 32"
              width="36"
              height="32"
              aria-hidden="true"
              fill="none"
              strokeLinecap="round"
              strokeWidth="2.4"
            >
              <path d="M8 19a10 10 0 0 1 20 0" fill="#ef9243" />
              <path d="M18 2v3M5 7l2 2M31 7l-2 2" stroke="#ef9243" />
              <path d="M2 19h32M6 24h24M13 29h10" stroke="currentColor" />
            </svg>
            hopesndreams
          </Link>
          <nav aria-label="Main" className="flex items-center gap-1">
            <Link
              to="/"
              activeOptions={{ exact: true, includeSearch: false }}
              activeProps={activeNavLink}
              className={cn(navLink, applications && activeNavLink.className)}
            >
              <Icon name="case" className="hidden size-4 md:block" />
              Applications
            </Link>
            <Link to="/profile" activeProps={activeNavLink} className={navLink}>
              <Icon name="person" className="hidden size-4 md:block" />
              Profile
            </Link>
            <Link to="/resumes" activeProps={activeNavLink} className={navLink}>
              <Icon name="file" className="hidden size-4 md:block" />
              Resumes
            </Link>
          </nav>
          <QuickFind />
        </div>
      </header>
      <Outlet />
      <ToastHost />
    </>
  );
}
