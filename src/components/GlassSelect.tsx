import {
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { Check, ChevronDown } from "lucide-react";

export interface GlassSelectOption<T extends string | number = string> {
  value: T;
  label: string;
  description?: string;
  disabled?: boolean;
}

export interface GlassSelectProps<T extends string | number = string> {
  id?: string;
  ariaLabel?: string;
  ariaLabelledBy?: string;
  value: T;
  options: readonly GlassSelectOption<T>[];
  onChange: (value: T) => void;
  placeholder?: string;
  disabled?: boolean;
  className?: string;
  size?: "sm" | "md";
  align?: "left" | "right";
}

interface PopoverPosition {
  top?: number;
  bottom?: number;
  left: number;
  minWidth: number;
  maxHeight: number;
  placement: "bottom" | "top";
}

export function GlassSelect<T extends string | number = string>({
  id,
  ariaLabel,
  ariaLabelledBy,
  value,
  options,
  onChange,
  placeholder = "Select...",
  disabled = false,
  className = "",
  size = "md",
  align = "left",
}: GlassSelectProps<T>) {
  const [open, setOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState<number>(-1);
  const [pos, setPos] = useState<PopoverPosition | null>(null);

  const triggerRef = useRef<HTMLButtonElement>(null);
  const popoverRef = useRef<HTMLDivElement>(null);
  const optionRefs = useRef<(HTMLButtonElement | null)[]>([]);

  const generatedId = useId();
  const listboxId = `${generatedId}-listbox`;

  const selectedIndex = options.findIndex((opt) => opt.value === value);
  const selectedOption = selectedIndex >= 0 ? options[selectedIndex] : undefined;

  const updatePosition = useCallback(() => {
    const trigger = triggerRef.current;
    if (!trigger) return;

    const rect = trigger.getBoundingClientRect();
    const viewportW = window.innerWidth;
    const viewportH = window.innerHeight;
    const gap = 6;
    const margin = 12;
    const estimatedHeight = Math.min(options.length * 38 + 14, 260);
    const spaceBelow = viewportH - rect.bottom - margin;
    const spaceAbove = rect.top - margin;

    const openUpward = spaceBelow < estimatedHeight && spaceAbove > spaceBelow;
    const minWidth = Math.max(rect.width, 168);

    let left = align === "right" ? rect.right - minWidth : rect.left;
    if (left + minWidth > viewportW - margin) {
      left = Math.max(margin, viewportW - margin - minWidth);
    }
    if (left < margin) {
      left = margin;
    }

    if (openUpward) {
      setPos({
        bottom: viewportH - rect.top + gap,
        left,
        minWidth,
        maxHeight: Math.max(120, Math.min(260, spaceAbove - gap)),
        placement: "top",
      });
    } else {
      setPos({
        top: rect.bottom + gap,
        left,
        minWidth,
        maxHeight: Math.max(120, Math.min(260, spaceBelow - gap)),
        placement: "bottom",
      });
    }
  }, [align, options.length]);

  const findNextEnabledIndex = useCallback(
    (startIndex: number, direction: 1 | -1) => {
      if (options.length === 0) return -1;
      for (let step = 0; step < options.length; step++) {
        const idx =
          (startIndex + direction * step + options.length) % options.length;
        if (!options[idx].disabled) return idx;
      }
      return -1;
    },
    [options]
  );

  const openMenu = useCallback(
    (initialIndex?: number) => {
      if (disabled || options.length === 0) return;
      const targetIndex =
        initialIndex !== undefined
          ? initialIndex
          : selectedIndex >= 0 && !options[selectedIndex]?.disabled
            ? selectedIndex
            : findNextEnabledIndex(0, 1);
      setActiveIndex(targetIndex);
      setOpen(true);
      window.dispatchEvent(
        new CustomEvent("jettkit:glass-select-open", { detail: listboxId })
      );
    },
    [disabled, findNextEnabledIndex, listboxId, options, selectedIndex]
  );

  const closeMenu = useCallback((returnFocus = false) => {
    setOpen(false);
    if (returnFocus) {
      requestAnimationFrame(() => {
        triggerRef.current?.focus();
      });
    }
  }, []);

  const selectIndex = useCallback(
    (index: number) => {
      const opt = options[index];
      if (!opt || opt.disabled) return;
      onChange(opt.value);
      closeMenu(true);
    },
    [closeMenu, onChange, options]
  );

  useLayoutEffect(() => {
    if (!open) return;
    updatePosition();
  }, [open, updatePosition]);

  useEffect(() => {
    if (!open) return;

    const handlePointerDown = (event: PointerEvent) => {
      const target = event.target as Node;
      if (
        triggerRef.current?.contains(target) ||
        popoverRef.current?.contains(target)
      ) {
        return;
      }
      closeMenu(false);
    };

    const handleViewportChange = () => {
      updatePosition();
    };

    const handleOtherSelectOpen = (event: Event) => {
      const otherId = (event as CustomEvent<string>).detail;
      if (otherId && otherId !== listboxId) {
        closeMenu(false);
      }
    };

    document.addEventListener("pointerdown", handlePointerDown, true);
    window.addEventListener("resize", handleViewportChange);
    window.addEventListener("scroll", handleViewportChange, true);
    window.addEventListener("jettkit:glass-select-open", handleOtherSelectOpen);

    return () => {
      document.removeEventListener("pointerdown", handlePointerDown, true);
      window.removeEventListener("resize", handleViewportChange);
      window.removeEventListener("scroll", handleViewportChange, true);
      window.removeEventListener(
        "jettkit:glass-select-open",
        handleOtherSelectOpen
      );
    };
  }, [closeMenu, listboxId, open, updatePosition]);

  useEffect(() => {
    if (!open || activeIndex < 0) return;
    optionRefs.current[activeIndex]?.scrollIntoView({ block: "nearest" });
  }, [activeIndex, open]);

  const handleKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (disabled) return;

    if (!open) {
      if (
        event.key === "Enter" ||
        event.key === " " ||
        event.key === "ArrowDown"
      ) {
        event.preventDefault();
        openMenu();
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        openMenu(
          selectedIndex >= 0
            ? selectedIndex
            : findNextEnabledIndex(options.length - 1, -1)
        );
      }
      return;
    }

    switch (event.key) {
      case "ArrowDown": {
        event.preventDefault();
        const next = findNextEnabledIndex(
          activeIndex < 0 ? 0 : (activeIndex + 1) % options.length,
          1
        );
        setActiveIndex(next);
        break;
      }
      case "ArrowUp": {
        event.preventDefault();
        const prev = findNextEnabledIndex(
          activeIndex < 0
            ? options.length - 1
            : (activeIndex - 1 + options.length) % options.length,
          -1
        );
        setActiveIndex(prev);
        break;
      }
      case "Home": {
        event.preventDefault();
        setActiveIndex(findNextEnabledIndex(0, 1));
        break;
      }
      case "End": {
        event.preventDefault();
        setActiveIndex(findNextEnabledIndex(options.length - 1, -1));
        break;
      }
      case "Enter":
      case " ": {
        event.preventDefault();
        if (activeIndex >= 0) {
          selectIndex(activeIndex);
        }
        break;
      }
      case "Escape": {
        event.preventDefault();
        closeMenu(true);
        break;
      }
      case "Tab": {
        closeMenu(false);
        break;
      }
    }
  };

  const sizeClasses =
    size === "sm"
      ? "px-3 py-1.5 text-[12px] rounded-[10px]"
      : "px-3 py-2 text-[13px] rounded-[10px]";

  return (
    <>
      <button
        ref={triggerRef}
        id={id}
        type="button"
        role="combobox"
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={open ? listboxId : undefined}
        aria-activedescendant={
          open && activeIndex >= 0 ? `${listboxId}-opt-${activeIndex}` : undefined
        }
        disabled={disabled}
        onClick={() => (open ? closeMenu(false) : openMenu())}
        onKeyDown={handleKeyDown}
        className={`group inline-flex items-center justify-between gap-2 border text-left font-medium transition-colors duration-150 ${sizeClasses} ${
          open
            ? "border-[var(--border-strong)] bg-[var(--bg-surface)] text-[var(--text-primary)] shadow-sm"
            : "border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-primary)] hover:border-[var(--border-strong)] hover:bg-[var(--bg-surface)]"
        } ${disabled ? "cursor-not-allowed opacity-50" : "cursor-pointer"} ${className}`}
      >
        <span className="truncate">
          {selectedOption ? selectedOption.label : placeholder}
        </span>
        <ChevronDown
          className={`h-3.5 w-3.5 shrink-0 text-[var(--text-muted)] transition-transform duration-150 group-hover:text-[var(--text-primary)] ${
            open ? "rotate-180 text-[var(--text-primary)]" : ""
          }`}
          aria-hidden="true"
        />
      </button>

      {open &&
        pos &&
        createPortal(
          <div
            ref={popoverRef}
            id={listboxId}
            role="listbox"
            aria-label={ariaLabel}
            aria-labelledby={ariaLabelledBy}
            style={{
              position: "fixed",
              top: pos.top,
              bottom: pos.bottom,
              left: pos.left,
              minWidth: pos.minWidth,
              maxHeight: pos.maxHeight,
              zIndex: 9999,
            }}
            className="glass-select-popover overflow-y-auto rounded-[14px] p-1.5"
          >
            {options.map((opt, index) => {
              const isSelected = opt.value === value;
              const isActive = index === activeIndex;

              return (
                <button
                  key={String(opt.value)}
                  ref={(el) => {
                    optionRefs.current[index] = el;
                  }}
                  id={`${listboxId}-opt-${index}`}
                  type="button"
                  role="option"
                  aria-selected={isSelected}
                  disabled={opt.disabled}
                  onMouseEnter={() => {
                    if (!opt.disabled) setActiveIndex(index);
                  }}
                  onMouseDown={(e) => {
                    // Prevent trigger blur before click completes
                    e.preventDefault();
                  }}
                  onClick={() => selectIndex(index)}
                  className={`flex w-full items-center justify-between gap-3 rounded-[9px] px-2.5 py-2 text-left text-[13px] transition-colors duration-100 ${
                    opt.disabled
                      ? "cursor-not-allowed opacity-45"
                      : "cursor-pointer"
                  } ${
                    isSelected
                      ? "bg-[var(--nav-active-bg)] font-semibold text-[var(--text-primary)]"
                      : isActive
                        ? "bg-[var(--nav-active-bg)]/75 text-[var(--text-primary)]"
                        : "text-[var(--text-secondary)] hover:bg-[var(--nav-active-bg)]/75 hover:text-[var(--text-primary)]"
                  }`}
                >
                  <span className="truncate">{opt.label}</span>
                  {isSelected && (
                    <Check
                      className="h-3.5 w-3.5 shrink-0 text-[var(--text-primary)]"
                      aria-hidden="true"
                    />
                  )}
                </button>
              );
            })}
          </div>,
          document.body
        )}
    </>
  );
}
