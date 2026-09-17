--
-- PostgreSQL database dump
--

-- Dumped from database version 14.17 (Homebrew)
-- Dumped by pg_dump version 14.17 (Homebrew)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: form_response_data; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.form_response_data (
    id uuid NOT NULL,
    response_id uuid NOT NULL,
    data jsonb NOT NULL
);


--
-- Name: form_versions; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.form_versions (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    form_id uuid NOT NULL,
    version integer NOT NULL,
    structure jsonb NOT NULL,
    created_at timestamp with time zone DEFAULT now()
);


--
-- Name: forms; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.forms (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name character varying(255) NOT NULL,
    description text,
    created_by uuid NOT NULL,
    created_at timestamp with time zone DEFAULT now(),
    archived boolean DEFAULT false NOT NULL
);


--
-- Name: forms_responses; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.forms_responses (
    id uuid NOT NULL,
    form_id uuid NOT NULL,
    form_version_id uuid NOT NULL,
    user_id uuid,
    submitted_at timestamp with time zone DEFAULT now() NOT NULL,
    metadata jsonb NOT NULL
);


--
-- Name: form_response_data form_response_data_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.form_response_data
    ADD CONSTRAINT form_response_data_pkey PRIMARY KEY (id);


--
-- Name: form_versions form_versions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.form_versions
    ADD CONSTRAINT form_versions_pkey PRIMARY KEY (id);


--
-- Name: forms forms_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.forms
    ADD CONSTRAINT forms_pkey PRIMARY KEY (id);


--
-- Name: forms_responses forms_responses_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.forms_responses
    ADD CONSTRAINT forms_responses_pkey PRIMARY KEY (id);


--
-- Name: form_response_data form_response_data_response_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.form_response_data
    ADD CONSTRAINT form_response_data_response_id_fkey FOREIGN KEY (response_id) REFERENCES public.forms_responses(id) ON DELETE CASCADE;


--
-- Name: form_versions form_versions_form_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.form_versions
    ADD CONSTRAINT form_versions_form_id_fkey FOREIGN KEY (form_id) REFERENCES public.forms(id) ON DELETE CASCADE;


--
-- Name: forms_responses forms_responses_form_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.forms_responses
    ADD CONSTRAINT forms_responses_form_id_fkey FOREIGN KEY (form_id) REFERENCES public.forms(id) ON DELETE CASCADE;


--
-- Name: forms_responses forms_responses_form_version_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.forms_responses
    ADD CONSTRAINT forms_responses_form_version_id_fkey FOREIGN KEY (form_version_id) REFERENCES public.form_versions(id) ON DELETE CASCADE;


--
-- PostgreSQL database dump complete
--

