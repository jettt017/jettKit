import { useReveal } from '../hooks/useMotion';

interface FooterProps {
  onOpenRelease: () => void;
}

export function Footer({ onOpenRelease }: FooterProps) {
  const { ref, visible } = useReveal<HTMLElement>({
    threshold: 0.1,
    rootMargin: '0px 0px -16px 0px',
  });

  return (
    <footer ref={ref} className={`reveal${visible ? ' is-visible' : ''}`}>
      <a className="brand" href="#top">
        JettKit
      </a>
      <small>Designed by Gani Abi Saputra Van Sigu</small>
      <button type="button" className="release" onClick={onOpenRelease}>
        Release info
      </button>
    </footer>
  );
}
