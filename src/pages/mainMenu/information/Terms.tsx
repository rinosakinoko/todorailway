import { TextViewer } from "./TextViewer";
import privacyPolicyMd from "../../../assets/terms/PrivacyPolicy.md?raw";
import termsOfServiceMd from "../../../assets/terms/TermsOfService.md?raw";
import Markdown from "react-markdown";
import { SquareArrowOutUpRight } from "lucide-react";

const components = {
  h1: (props: React.HTMLAttributes<HTMLHeadingElement>) => (
    <h1 {...props} className="mb-4 text-4xl font-bold" />
  ),
  h2: (props: React.HTMLAttributes<HTMLHeadingElement>) => (
    <h2 {...props} className="mt-8 mb-2 text-2xl font-bold text-white" />
  ),
  h3: (props: React.HTMLAttributes<HTMLHeadingElement>) => (
    <h3 {...props} className="mt-6 mb-2 text-xl font-bold text-white" />
  ),
  p: (props: React.HTMLAttributes<HTMLParagraphElement>) => (
    <p {...props} className="mb-4" />
  ),
  ul: (props: React.HTMLAttributes<HTMLUListElement>) => (
    <ul {...props} className="mb-4 list-disc pl-5" />
  ),
  ol: (props: React.HTMLAttributes<HTMLOListElement>) => (
    <ol {...props} className="mb-4 list-decimal pl-5" />
  ),
  li: (props: React.LiHTMLAttributes<HTMLLIElement>) => (
    <li {...props} className="mb-2" />
  ),
  hr: (props: React.HTMLAttributes<HTMLHRElement>) => (
    <hr {...props} className="my-4 border-t border-mist-600" />
  ),
  a: (props: React.AnchorHTMLAttributes<HTMLAnchorElement>) => (
    <a
      {...props}
      className="items-center gap-1 text-sky-400 hover:text-sky-300"
      target="_blank"
      rel="noopener noreferrer"
    >
      {props.children}{" "}
      <SquareArrowOutUpRight size={16} className="inline-block" />
    </a>
  ),
};

export function PrivacyPolicy({ close }: { close: () => void }) {
  return (
    <TextViewer close={close}>
      <Markdown components={components}>{privacyPolicyMd}</Markdown>
    </TextViewer>
  );
}

export function TermsOfService({ close }: { close: () => void }) {
  return (
    <TextViewer close={close}>
      <Markdown components={components}>{termsOfServiceMd}</Markdown>
    </TextViewer>
  );
}
