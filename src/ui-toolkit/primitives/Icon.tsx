import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  ArrowUpRight,
  Check,
  ChevronDown,
  Clock,
  FileText,
  Plus,
  RefreshCw,
  Search,
  SlidersHorizontal,
  Sparkles,
  UserRound,
  X,
} from "lucide-react";

import { cn } from "../cn.ts";

const icons = {
  filters: SlidersHorizontal,
  search: Search,
  file: FileText,
  person: UserRound,
  spark: Sparkles,
  clock: Clock,
  check: Check,
  chevronDown: ChevronDown,
  arrowDown: ArrowDown,
  arrowUp: ArrowUp,
  arrowRight: ArrowRight,
  arrowLeft: ArrowLeft,
  arrowUpRight: ArrowUpRight,
  plus: Plus,
  refresh: RefreshCw,
  close: X,
};

export function Icon({ name, className }: { name: keyof typeof icons; className?: string }) {
  const Glyph = icons[name];
  return (
    <Glyph
      aria-hidden="true"
      strokeWidth={1.8}
      className={cn("inline-block size-[1em] shrink-0 align-[-0.15em]", className)}
    />
  );
}
