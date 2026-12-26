import { FAQ_ITEMS } from '../data/content';

export function FaqSection() {
  return (
    <section id="faq">
      <h2>
        Common
        <br />
        <em>questions.</em>
      </h2>
      <div>
        {FAQ_ITEMS.map((item) => (
          <details key={item.question}>
            <summary>{item.question}</summary>
            <p>{item.answer}</p>
          </details>
        ))}
      </div>
    </section>
  );
}
