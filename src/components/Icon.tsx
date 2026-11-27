import type { LucideIcon, LucideProps } from "lucide-react";

/** One optical size and stroke for every chrome control. Brand logos stay as real images. */
export const ICON_SIZE = 20;
export const ICON_STROKE = 1.75;

export function Icon({
  icon: Glyph,
  size = ICON_SIZE,
  strokeWidth = ICON_STROKE,
  className,
  ...rest
}: { icon: LucideIcon } & Omit<LucideProps, "ref">) {
  return <Glyph size={size} strokeWidth={strokeWidth} className={className} aria-hidden="true" absoluteStrokeWidth {...rest} />;
}

export {
  AppWindow,
  KeyRound,
  LogOut,
  Bell,
  Bot,
  CheckCheck,
  ChevronLeft,
  Copy,
  Languages,
  ListTree,
  LoaderCircle,
  Lock,
  Minus,
  Moon,
  Pause,
  Play,
  Plus,
  RotateCw,
  Settings,
  Sparkles,
  Square,
  Trash2,
  UserRound,
  Shield,
  WandSparkles,
  X,
} from "lucide-react";
