import {Link, createFileRoute, notFound} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {BRAND} from "../../brand";
import {Eyebrow} from "../../components/eyebrow";
import {RfdHeader} from "../../components/rfdHeader";
import {RfdPagination} from "../../components/rfdPagination";
import {RfdProse} from "../../components/rfdProse";
import {SectionContainer} from "../../components/sectionContainer";
import {useTranslations} from "../../i18n";
import {useRfdsTranslations} from "../../i18n/messages/rfds";

//
// Style.
//

const Article = tiwi.article`
  space-y-8
`;

const NotFoundStack = tiwi.div`
  space-y-5
`;

const NotFoundTitle = tiwi.h1`
  text-primary
  text-3xl
  font-semibold
  sm:text-4xl
`;

const NotFoundDescription = tiwi.p`
  text-secondary
  max-w-lg
  text-base
  leading-relaxed
`;

const BackLink = tiwi(Link)`
  bg-inverse
  text-on-inverse
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  rounded-lg
  px-4
  py-2.5
  text-sm
  font-medium
  transition-opacity
  hover:opacity-85

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

//
// Component.
//

const RfdDetailPage: FC = () => {
  const {rfd, html, adjacent} = Route.useLoaderData();

  return (
    <>
      <SectionContainer width="narrow" spacing="compact">
        <Article>
          <RfdHeader rfd={rfd} />
          <RfdProse html={html} />
        </Article>
      </SectionContainer>

      <SectionContainer width="narrow" spacing="compact" hasTopBorder>
        <RfdPagination
          previous={adjacent.previous}
          next={adjacent.next}
          fileName={rfd.fileName}
        />
      </SectionContainer>
    </>
  );
};

const RfdNotFoundView: FC = () => {
  const shared = useTranslations();
  const t = useRfdsTranslations();
  const {id} = Route.useParams();

  return (
    <SectionContainer width="narrow" spacing="hero">
      <NotFoundStack>
        <Eyebrow>{t("rfds.notFound.eyebrow")}</Eyebrow>
        <NotFoundTitle>{shared("rfds.notFound.title")}</NotFoundTitle>
        <NotFoundDescription>
          {t("rfds.notFound.description", {id, brand: BRAND.name})}
        </NotFoundDescription>
        <div>
          <BackLink to="/rfds">{t("rfds.notFound.backToArchive")}</BackLink>
        </div>
      </NotFoundStack>
    </SectionContainer>
  );
};

export const Route = createFileRoute("/rfds/$id")({
  loader: async ({params}) => {
    const {findRfdByParam, getAdjacentRfds, loadRfdBodyHtml} =
      await import("../../lib/rfds");
    const rfd = findRfdByParam(params.id);
    if (rfd === undefined) {
      throw notFound();
    }
    const html = await loadRfdBodyHtml(rfd.id);
    if (html === undefined) {
      throw notFound();
    }
    return {
      rfd,
      html,
      adjacent: getAdjacentRfds(rfd.id),
    };
  },
  head: ({loaderData}) => {
    if (loaderData === undefined) {
      return {
        meta: [{title: BRAND.pageTitle("rfds.notFound.title")}],
      };
    }
    const {rfd} = loaderData;
    const title = `${rfd.id}: ${rfd.title} — ${BRAND.name}`;
    const description = rfd.summary.length > 0 ? rfd.summary : rfd.title;

    return {
      meta: [
        {title},
        {name: "description", content: description},
        {property: "og:title", content: title},
        {property: "og:description", content: description},
        {property: "og:type", content: "article"},
      ],
    };
  },
  component: RfdDetailPage,
  notFoundComponent: RfdNotFoundView,
});
