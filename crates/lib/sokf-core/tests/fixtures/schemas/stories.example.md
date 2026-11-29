---
type: Stories
id: stories-example
title: Following references
description: "Users click the name of a file or an image in any window, and the editor or the image viewer shows it."
---

# Following references

This document holds the stories of a user who follows references. The user clicks the name of a file or an image in any window, and the editor or the image viewer shows it. Each story links the contracts that deliver it.

- [ST-1 A user can open a file from its name in any window](#st-1)
- [ST-2 A user can see an image from its file name](#st-2)
- [ST-3 A user can change what a click opens while working](#st-3)

## <a id="st-1"></a>ST-1 A user can open a file from its name in any window

AS A [user][sokf:glossary#user], I WANT to click a file name and line number and see that line in the editor, SO THAT I reach the code in one click.

Planned: When a click matches no rule set, the user sees which pattern failed, as [the issue on failed patterns][sokf:issue-001-feature-report-failed-pattern] describes.

> A compiler error names the file and the line, and typing them into the editor again is slow and leads to mistakes.

Contracts: [PLUMB][sokf:contract-plumbing].

Flows: [Show an image][sokf:architecture#show-an-image].

## <a id="st-2"></a>ST-2 A user can see an image from its file name

AS A [user][sokf:glossary#user], I WANT to click the name of an image file and see the image, SO THAT I look at a picture in one click.

> An image named in a mail message or a directory listing is only text in the window that shows it.

Contracts: [PLUMB][sokf:contract-plumbing].

## <a id="st-3"></a>ST-3 A user can change what a click opens while working

AS A [user][sokf:glossary#user], I WANT to change the rules and have the new rules apply to my next click, SO THAT I fix a rule and keep my windows open.

Contracts: [PLUMB][sokf:contract-plumbing].
